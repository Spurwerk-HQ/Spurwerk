// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Connections from the app to a fake peer on this machine, with the reader of the peer's replies.

use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, Thread};

use crate::frame::{REPLY_LEN, Reply, decode_reply};
use crate::peer::{self, Pace, PeerLog, Station};

/// The transport of a connection.
#[derive(Clone, Copy, Debug)]
pub enum Transport {
    /// One datagram per frame, as to a Z21.
    Udp,
    /// One byte stream over loopback, as to JMRI's WebSocket; `nodelay` sets `TCP_NODELAY` on the
    /// app's side.
    Tcp { nodelay: bool },
    /// One byte stream through a pipe drained at a line rate, as to a serial command station.
    Serial { baud: u32 },
}

/// How one connection is set up for a run.
#[derive(Clone, Debug)]
pub struct LinkSpec {
    pub name: &'static str,
    pub transport: Transport,
    /// Bytes of every frame on this connection.
    pub frame_len: usize,
    /// Least time between two drive frames of the queue writer: the backend's own pacing.
    pub send_interval_ns: u64,
    /// How fast the peer processes drive frames; a serial peer is paced by its line instead.
    pub pace: Pace,
    /// Drive frames the queue writer may have below the app; `None` leaves it to the OS buffers.
    pub window_frames: Option<u64>,
}

impl LinkSpec {
    /// Nanoseconds one byte takes on a serial line with start and stop bit (8N1).
    pub fn line_byte_ns(&self) -> Option<u64> {
        match self.transport {
            Transport::Serial { baud } => Some(10_000_000_000 / u64::from(baud.max(1))),
            Transport::Udp | Transport::Tcp { .. } => None,
        }
    }
}

/// The app's write side of a connection.
pub enum Wire {
    Udp(UdpSocket),
    Tcp(TcpStream),
    Pipe(PipeWriter),
}

impl Wire {
    /// Writes one whole frame, blocking while the OS buffer is full.
    pub fn send(&mut self, frame: &[u8]) -> io::Result<()> {
        match self {
            Wire::Udp(s) => {
                if s.send(frame)? == frame.len() {
                    Ok(())
                } else {
                    Err(io::Error::new(io::ErrorKind::WriteZero, "short datagram"))
                }
            }
            Wire::Tcp(s) => s.write_all(frame),
            Wire::Pipe(p) => p.write_all(frame),
        }
    }

    /// Another handle to the same connection.
    pub fn try_clone(&self) -> io::Result<Wire> {
        Ok(match self {
            Wire::Udp(s) => Wire::Udp(s.try_clone()?),
            Wire::Tcp(s) => Wire::Tcp(s.try_clone()?),
            Wire::Pipe(p) => Wire::Pipe(p.try_clone()?),
        })
    }
}

/// What the reply reader learnt from the peer.
#[derive(Default)]
pub struct Feedback {
    /// Bytes of drive frames the peer has processed.
    pub processed: AtomicU64,
    /// The latest trial whose stop the peer confirmed.
    pub confirmed_trial: AtomicU64,
    /// The thread that writes queued frames; woken by every reply.
    pub writer: OnceLock<Thread>,
    /// The lane's thread; woken by every reply.
    pub lane: OnceLock<Thread>,
}

impl Feedback {
    fn apply(&self, reply: Reply) {
        match reply {
            Reply::Processed(v) => {
                self.processed.fetch_max(v, Ordering::SeqCst);
            }
            Reply::StopConfirmed(t) => {
                self.confirmed_trial.fetch_max(t, Ordering::SeqCst);
            }
        }
        for t in [self.writer.get(), self.lane.get()].into_iter().flatten() {
            t.unpark();
        }
    }
}

/// One open connection to a running fake peer.
pub struct Link {
    pub spec: LinkSpec,
    pub wire: Wire,
    pub peer: Arc<PeerLog>,
    pub feedback: Arc<Feedback>,
}

fn spawn(name: String, f: impl FnOnce() + Send + 'static) -> io::Result<()> {
    thread::Builder::new().name(name).spawn(f).map(drop)
}

fn read_stream_replies(mut r: impl Read, fb: &Feedback) {
    let mut buf = [0u8; REPLY_LEN];
    while r.read_exact(&mut buf).is_ok() {
        if let Some(reply) = decode_reply(&buf) {
            fb.apply(reply);
        }
    }
}

/// Starts the fake peer of `spec`, connects to it and starts the reader of its replies.
pub fn open(spec: LinkSpec) -> io::Result<Link> {
    let peer = Arc::new(PeerLog::default());
    let feedback = Arc::new(Feedback::default());
    let station = Station::new(Arc::clone(&peer), spec.pace);
    let fb = Arc::clone(&feedback);
    let wire = match spec.transport {
        Transport::Tcp { nodelay } => {
            let listener = TcpListener::bind("127.0.0.1:0")?;
            let app = TcpStream::connect(listener.local_addr()?)?;
            let (theirs, _) = listener.accept()?;
            app.set_nodelay(nodelay)?;
            theirs.set_nodelay(true)?;
            spawn(format!("peer-{}", spec.name), move || {
                peer::run_tcp(theirs, station)
            })?;
            let replies = app.try_clone()?;
            spawn(format!("replies-{}", spec.name), move || {
                read_stream_replies(replies, &fb)
            })?;
            Wire::Tcp(app)
        }
        Transport::Udp => {
            let theirs = UdpSocket::bind("127.0.0.1:0")?;
            let app = UdpSocket::bind("127.0.0.1:0")?;
            app.connect(theirs.local_addr()?)?;
            spawn(format!("peer-{}", spec.name), move || {
                peer::run_udp(theirs, station)
            })?;
            let replies = app.try_clone()?;
            spawn(format!("replies-{}", spec.name), move || {
                let mut buf = [0u8; REPLY_LEN];
                while let Ok(n) = replies.recv(&mut buf) {
                    if n == REPLY_LEN
                        && let Some(reply) = decode_reply(&buf)
                    {
                        fb.apply(reply);
                    }
                }
            })?;
            Wire::Udp(app)
        }
        Transport::Serial { .. } => {
            let byte_ns = spec.line_byte_ns().unwrap_or(1);
            let (to_peer, app): (PipeReader, PipeWriter) = io::pipe()?;
            let (replies, back): (PipeReader, PipeWriter) = io::pipe()?;
            spawn(format!("peer-{}", spec.name), move || {
                peer::run_serial(to_peer, back, station, byte_ns);
            })?;
            spawn(format!("replies-{}", spec.name), move || {
                read_stream_replies(replies, &fb)
            })?;
            Wire::Pipe(app)
        }
    };
    Ok(Link {
        spec,
        wire,
        peer,
        feedback,
    })
}
