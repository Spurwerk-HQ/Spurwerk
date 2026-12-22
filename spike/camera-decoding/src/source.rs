// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A camera's receiver: RTSP 1.0 with RTP interleaved over TCP through `retina`, or MJPEG over
//! HTTP, on a thread of its own with a single-threaded Tokio runtime.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{SyncSender, TrySendError};
use std::time::Instant;

use futures_util::StreamExt;
use retina::client::{PlayOptions, Session, SessionOptions, SetupOptions, Transport};
use retina::codec::{CodecItem, FrameFormat, ParametersRef};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use crate::frame::{Codec, Encoded};
use crate::limits;

/// Counters a receiver keeps for the run's results.
#[derive(Default)]
pub struct Counters {
    pub received: AtomicU64,
    /// Access units skipped while a new decoder waits for its first key frame.
    pub skipped_at_start: AtomicU64,
    /// Access units not handed to the decoder because its queue was full, up to the next key frame.
    pub dropped: AtomicU64,
    pub refused: AtomicU64,
}

/// Where a camera's pictures come from.
#[derive(Clone, Debug)]
pub enum Source {
    Rtsp(String),
    HttpMjpeg { host: String, path: String },
}

impl Source {
    pub fn parse(url: &str) -> Option<Self> {
        if url.starts_with("rtsp://") {
            return Some(Self::Rtsp(url.to_owned()));
        }
        let rest = url.strip_prefix("http://")?;
        let (host, path) = rest.split_once('/')?;
        Some(Self::HttpMjpeg {
            host: host.to_owned(),
            path: format!("/{path}"),
        })
    }
}

/// Hands encoded pictures to the decoder; drops until the next key frame once its queue is full.
struct Sink {
    tx: SyncSender<Encoded>,
    counters: Arc<Counters>,
    waiting_for_key: bool,
    /// Whether the decoder has had its first key frame.
    started: bool,
}

/// Whether the receiver should go on.
enum Flow {
    Go,
    Stop,
}

impl Sink {
    fn offer(&mut self, e: Encoded) -> Flow {
        self.counters.received.fetch_add(1, Ordering::Relaxed);
        if self.waiting_for_key && !e.key {
            let counter = if self.started {
                &self.counters.dropped
            } else {
                &self.counters.skipped_at_start
            };
            counter.fetch_add(1, Ordering::Relaxed);
            return Flow::Go;
        }
        match self.tx.try_send(e) {
            Ok(()) => {
                self.waiting_for_key = false;
                self.started = true;
                Flow::Go
            }
            Err(TrySendError::Full(_)) => {
                self.counters.dropped.fetch_add(1, Ordering::Relaxed);
                self.waiting_for_key = true;
                Flow::Go
            }
            Err(TrySendError::Disconnected(_)) => Flow::Stop,
        }
    }
}

/// Receives from `source` until `stop` is set, the decoder goes away or the stream fails.
pub fn run(
    source: &Source,
    codec: Codec,
    tx: SyncSender<Encoded>,
    counters: Arc<Counters>,
    stop: Arc<AtomicBool>,
) -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let mut sink = Sink {
        tx,
        counters,
        // A decoder can start only at a key frame.
        waiting_for_key: true,
        started: false,
    };
    rt.block_on(async {
        match source {
            Source::Rtsp(url) => rtsp(url, codec, &mut sink, &stop).await,
            Source::HttpMjpeg { host, path } => mjpeg(host, path, &mut sink, &stop).await,
        }
    })
}

/// Opens an RTSP session on the first video stream with `format`.
pub async fn open_rtsp(url: &str, format: FrameFormat) -> Result<retina::client::Demuxed, String> {
    let url = url::Url::parse(url).map_err(|e| e.to_string())?;
    let options = SessionOptions::default().user_agent(String::from("spurwerk-camera-spike"));
    let mut session = Session::describe(url, options)
        .await
        .map_err(|e| e.to_string())?;
    let i = session
        .streams()
        .iter()
        .position(|s| s.media() == "video")
        .ok_or("no video stream")?;
    session
        .setup(
            i,
            SetupOptions::default()
                .transport(Transport::default())
                .frame_format(format),
        )
        .await
        .map_err(|e| e.to_string())?;
    session
        .play(PlayOptions::default())
        .await
        .map_err(|e| e.to_string())?
        .demuxed()
        .map_err(|e| e.to_string())
}

/// The display size of a stream from its parameter sets, as `retina` parsed them.
pub fn video_size(d: &retina::client::Demuxed, stream: usize) -> Option<(u32, u32)> {
    match d.streams().get(stream)?.parameters()? {
        ParametersRef::Video(v) => Some(v.pixel_dimensions()),
        _ => None,
    }
}

async fn rtsp(url: &str, codec: Codec, sink: &mut Sink, stop: &AtomicBool) -> Result<(), String> {
    let mut d = open_rtsp(url, FrameFormat::SIMPLE).await?;
    while let Some(item) = d.next().await {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        if let CodecItem::VideoFrame(f) = item.map_err(|e| e.to_string())? {
            let arrival = Instant::now();
            let size = video_size(&d, f.stream_id()).ok_or("no parameters")?;
            if let Err(r) = limits::check_size(codec, size) {
                sink.counters.refused.fetch_add(1, Ordering::Relaxed);
                return Err(format!("refused: {r}"));
            }
            let key = f.is_random_access_point();
            let e = Encoded {
                data: f.into_data(),
                arrival,
                key,
            };
            if let Flow::Stop = sink.offer(e) {
                return Ok(());
            }
        }
    }
    Err(String::from("stream ended"))
}

/// Largest header block of one multipart part.
const MAX_PART_HEADER_LINES: usize = 16;

async fn mjpeg(host: &str, path: &str, sink: &mut Sink, stop: &AtomicBool) -> Result<(), String> {
    let stream = tokio::net::TcpStream::connect(host)
        .await
        .map_err(|e| e.to_string())?;
    stream.set_nodelay(true).map_err(|e| e.to_string())?;
    let mut r = BufReader::new(stream);
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    r.get_mut()
        .write_all(req.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let mut line = String::new();
    // Response head: status line and headers up to the empty line.
    loop {
        line.clear();
        if r.read_line(&mut line).await.map_err(|e| e.to_string())? == 0 {
            return Err(String::from("connection closed in the response head"));
        }
        if line.trim().is_empty() {
            break;
        }
    }
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        let mut length = None;
        let mut lines = 0;
        // Part head: boundary, headers, empty line.
        loop {
            line.clear();
            if r.read_line(&mut line).await.map_err(|e| e.to_string())? == 0 {
                return Err(String::from("stream ended"));
            }
            lines += 1;
            if lines > MAX_PART_HEADER_LINES {
                return Err(String::from("part head too long"));
            }
            let t = line.trim();
            if let Some(v) = t.strip_prefix("Content-Length:") {
                length = v.trim().parse::<usize>().ok();
            } else if t.is_empty() && length.is_some() {
                break;
            }
        }
        let n = length.unwrap_or(0);
        if n > limits::JPEG_MAX_BYTES {
            sink.counters.refused.fetch_add(1, Ordering::Relaxed);
            return Err(format!("refused: {n} bytes"));
        }
        let mut data = vec![0; n];
        r.read_exact(&mut data).await.map_err(|e| e.to_string())?;
        let arrival = Instant::now();
        if let Err(e) = limits::check_jpeg(&data) {
            sink.counters.refused.fetch_add(1, Ordering::Relaxed);
            return Err(format!("refused: {e}"));
        }
        let e = Encoded {
            data,
            arrival,
            key: true,
        };
        if let Flow::Stop = sink.offer(e) {
            return Ok(());
        }
    }
}
