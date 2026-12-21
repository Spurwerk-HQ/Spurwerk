// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Recording by stream copy (ADR-0047 rules 2 and 3): the frames since the last key frame are
//! held in memory, and a recording starts with that key frame and is written fragment by
//! fragment, one fragment per key-frame interval.

use std::collections::VecDeque;
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use retina::codec::{CodecItem, FrameFormat, ParametersRef, VideoParametersCodec};

use crate::frame::Codec;
use crate::source::{self, Counters, Source};
use crate::writer::{self, FragmentWriter, Sample, TIMESCALE, Track};

/// Duration given to the last sample of a recording: one frame at 25 fps.
const FRAME_TICKS: u64 = (TIMESCALE / 25) as u64;

/// Upper bound of the pre-roll held in memory.
const PRE_ROLL_MAX_BYTES: usize = 64 * 1024 * 1024;

/// Options of a recording.
pub struct RecordArgs {
    pub url: String,
    pub writer: String,
    pub out: std::path::PathBuf,
    /// When the user presses record, after the camera was opened.
    pub start_after: Duration,
    pub length: Duration,
}

/// The pre-roll: the frames since the last key frame.
#[derive(Default)]
struct PreRoll {
    frames: VecDeque<Sample>,
    bytes: usize,
}

impl PreRoll {
    fn push(&mut self, s: Sample) {
        if s.key {
            self.frames.clear();
            self.bytes = 0;
        }
        self.bytes += s.data.len();
        self.frames.push_back(s);
        while self.bytes > PRE_ROLL_MAX_BYTES {
            match self.frames.pop_front() {
                Some(f) => self.bytes -= f.data.len(),
                None => break,
            }
        }
    }
}

/// The open recording: its file and writer.
struct Recording {
    file: std::fs::File,
    writer: Box<dyn FragmentWriter>,
    started: bool,
    fragments: u32,
    samples: u64,
    /// Decode time of the first sample of the queued fragment.
    fragment_start: u64,
    last_dts: u64,
}

impl Recording {
    fn add(&mut self, s: Sample) -> Result<(), String> {
        // A fragment ends at the first key frame at least a second after its start.
        if s.key && self.started && s.dts >= self.fragment_start + u64::from(TIMESCALE) {
            self.flush(s.dts)?;
            self.fragment_start = s.dts;
        }
        if !self.started && !s.key {
            return Ok(());
        }
        if !self.started {
            self.fragment_start = s.dts;
        }
        self.started = true;
        self.samples += 1;
        self.last_dts = s.dts;
        self.writer.push(s)
    }

    /// Writes the queued fragment and hands it to the operating system.
    fn flush(&mut self, next_dts: u64) -> Result<(), String> {
        if let Some(bytes) = self.writer.fragment(next_dts)? {
            self.file.write_all(&bytes).map_err(|e| e.to_string())?;
            self.file.flush().map_err(|e| e.to_string())?;
            self.fragments += 1;
        }
        Ok(())
    }
}

/// Records one camera; prints what was written.
pub fn run(args: &RecordArgs) -> Result<(), String> {
    match Source::parse(&args.url).ok_or("bad url")? {
        Source::Rtsp(url) => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?
            .block_on(rtsp(&url, args)),
        src @ Source::HttpMjpeg { .. } => mjpeg(src, args),
    }
}

fn open(args: &RecordArgs, track: Track) -> Result<Recording, String> {
    let mut writer = writer::create(&args.writer, track)?;
    let mut file = std::fs::File::create(&args.out).map_err(|e| e.to_string())?;
    file.write_all(&writer.init()?).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    Ok(Recording {
        file,
        writer,
        started: false,
        fragments: 0,
        samples: 0,
        fragment_start: 0,
        last_dts: 0,
    })
}

fn report(rec: &Recording, pre_roll_ms: f64) {
    println!(
        "recording: {} samples in {} fragments, pre-roll {pre_roll_ms:.0} ms before the request",
        rec.samples, rec.fragments
    );
}

fn track_of(params: &retina::codec::VideoParameters) -> Result<Track, String> {
    let (width, height) = params.pixel_dimensions();
    let entry = params
        .mp4_sample_entry()
        .build()
        .map_err(|e| e.to_string())?;
    let (vps, sps, pps) = match params.codec_params() {
        VideoParametersCodec::H264 { sps, pps } => (None, sps.to_vec(), pps.to_vec()),
        VideoParametersCodec::H265 { vps, sps, pps } => {
            (Some(vps.to_vec()), sps.to_vec(), pps.to_vec())
        }
        _ => {
            return Err(String::from(
                "RTSP recording of this codec is not in the spike",
            ));
        }
    };
    Ok(Track::H26x {
        entry,
        width,
        height,
        vps,
        sps,
        pps,
    })
}

async fn rtsp(url: &str, args: &RecordArgs) -> Result<(), String> {
    let mut d = source::open_rtsp(url, FrameFormat::MP4).await?;
    let opened = Instant::now();
    let mut pre = PreRoll::default();
    let mut rec: Option<Recording> = None;
    let mut pre_roll_ms = 0.0;
    let mut first: Option<i64> = None;
    while let Some(item) = d.next().await {
        let CodecItem::VideoFrame(f) = item.map_err(|e| e.to_string())? else {
            continue;
        };
        let ts = f.timestamp().elapsed();
        let base = *first.get_or_insert(ts);
        let dts = u64::try_from(ts - base).unwrap_or(0);
        let key = f.is_random_access_point();
        let stream = f.stream_id();
        let s = Sample {
            dts,
            data: f.into_data(),
            key,
        };
        let since = opened.elapsed();
        match rec.as_mut() {
            None if since >= args.start_after => {
                let Some(ParametersRef::Video(p)) =
                    d.streams().get(stream).and_then(|s| s.parameters())
                else {
                    return Err(String::from("no video parameters"));
                };
                let mut r = open(args, track_of(p)?)?;
                let pending = std::mem::take(&mut pre.frames);
                if let Some(k) = pending.front() {
                    pre_roll_ms = (dts.saturating_sub(k.dts)) as f64 * 1e3 / f64::from(TIMESCALE);
                }
                for p in pending {
                    r.add(p)?;
                }
                r.add(s)?;
                rec = Some(r);
            }
            None => pre.push(s),
            Some(r) => {
                r.add(s)?;
                if since >= args.start_after + args.length && key {
                    break;
                }
            }
        }
    }
    let mut r = rec.ok_or("recording never started")?;
    r.flush(r.last_dts + FRAME_TICKS)?;
    report(&r, pre_roll_ms);
    Ok(())
}

fn mjpeg(src: Source, args: &RecordArgs) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::sync_channel(64);
    let stop = Arc::new(AtomicBool::new(false));
    {
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            let _ = source::run(&src, Codec::Jpeg, tx, Arc::new(Counters::default()), stop);
        });
    }
    let opened = Instant::now();
    let mut rec: Option<Recording> = None;
    let mut first = None;
    for e in rx {
        let t0 = *first.get_or_insert(e.arrival);
        let dts = u64::try_from((e.arrival - t0).as_micros() * u128::from(TIMESCALE) / 1_000_000)
            .unwrap_or(u64::MAX);
        let since = opened.elapsed();
        if since < args.start_after {
            continue;
        }
        let r = match rec.as_mut() {
            Some(r) => r,
            None => {
                let (width, height) =
                    crate::limits::check_jpeg(&e.data).map_err(|e| e.to_string())?;
                rec.insert(open(args, Track::Jpeg { width, height })?)
            }
        };
        let s = Sample {
            dts,
            data: e.data,
            key: true,
        };
        r.add(s)?;
        if since >= args.start_after + args.length {
            break;
        }
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut r = rec.ok_or("recording never started")?;
    r.flush(r.last_dts + FRAME_TICKS)?;
    report(&r, 0.0);
    Ok(())
}
