// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fake command stations: they read frames in order, process drive frames at their own pace,
//! confirm stops and record what the harness measures.
//!
//! The peers stand in for hardware outside the computer, so they run at time-critical priority:
//! their own scheduling should not count against the app's path.

use std::io::{PipeReader, PipeWriter, Read, Write};
use std::net::{TcpStream, UdpSocket};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use thread_priority::{ThreadPriority, WinAPIThreadPriority, set_current_thread_priority};

use crate::clock::{now_ns, sleep_until};
use crate::frame::{self, Frame, FrameBuf, Kind, MAX_FRAME, Reply, StreamParser, encode_reply};

/// How fast a peer processes drive frames.
#[derive(Clone, Copy, Debug)]
pub enum Pace {
    /// As fast as it reads them.
    Fast,
    /// One drive frame per interval in nanoseconds; later frames wait in the buffers before it.
    Interval(u64),
}

/// What a peer saw during the armed trial.
#[derive(Default)]
pub struct PeerLog {
    trial: AtomicU64,
    trigger_ns: AtomicU64,
    /// Arrival of the trial's first locomotive stop.
    pub loco_stop_ns: AtomicU64,
    /// Arrival of the trial's first track-power-off.
    pub power_off_ns: AtomicU64,
    /// Drive frames processed after the trigger and before the stop: what was ahead of it.
    pub frames_ahead: AtomicU64,
    /// Drive frames processed after the stop and before the release.
    pub drive_after_stop: AtomicU64,
    /// Stop frames of the trial, repeats included.
    pub stop_frames: AtomicU64,
    /// Due time and arrival of every heartbeat.
    heartbeats: Mutex<Vec<(u64, u64)>>,
}

impl PeerLog {
    /// Starts recording a trial whose stop was triggered at `trigger_ns`.
    pub fn arm(&self, trial: u64, trigger_ns: u64) {
        for v in [
            &self.loco_stop_ns,
            &self.power_off_ns,
            &self.frames_ahead,
            &self.drive_after_stop,
            &self.stop_frames,
        ] {
            v.store(0, Ordering::SeqCst);
        }
        self.trigger_ns.store(trigger_ns, Ordering::SeqCst);
        self.trial.store(trial, Ordering::SeqCst);
    }

    /// Stops recording; called before the latch is released.
    pub fn disarm(&self) {
        self.trial.store(0, Ordering::SeqCst);
    }

    /// Takes the due times and arrivals of the heartbeats recorded so far.
    pub fn take_heartbeats(&self) -> Vec<(u64, u64)> {
        std::mem::take(
            &mut *self
                .heartbeats
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        )
    }

    fn on_drive(&self, now: u64) {
        if self.trial.load(Ordering::SeqCst) == 0 {
            return;
        }
        if self.loco_stop_ns.load(Ordering::SeqCst) != 0 {
            self.drive_after_stop.fetch_add(1, Ordering::Relaxed);
        } else if now >= self.trigger_ns.load(Ordering::SeqCst) {
            self.frames_ahead.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn on_stop(&self, kind: Kind, trial: u64, now: u64) {
        if trial == 0 || trial != self.trial.load(Ordering::SeqCst) {
            return;
        }
        self.stop_frames.fetch_add(1, Ordering::Relaxed);
        let slot = if kind == Kind::LocoStop {
            &self.loco_stop_ns
        } else {
            &self.power_off_ns
        };
        let _ = slot.compare_exchange(0, now, Ordering::SeqCst, Ordering::SeqCst);
    }

    fn on_heartbeat(&self, due_ns: u64, now: u64) {
        self.heartbeats
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((due_ns, now));
    }
}

/// The command-station logic every fake peer shares.
pub struct Station {
    log: Arc<PeerLog>,
    pace: Pace,
    processed: u64,
    next_free_ns: u64,
}

impl Station {
    pub fn new(log: Arc<PeerLog>, pace: Pace) -> Self {
        Self {
            log,
            pace,
            processed: 0,
            next_free_ns: 0,
        }
    }

    /// Handles one frame and returns the reply to send.
    fn handle(&mut self, f: Frame) -> Option<Reply> {
        match f.kind {
            Kind::Drive => {
                if let Pace::Interval(interval) = self.pace {
                    self.next_free_ns = self.next_free_ns.max(now_ns()) + interval;
                    sleep_until(self.next_free_ns);
                }
                self.log.on_drive(now_ns());
                self.processed += f.len as u64;
                Some(Reply::Processed(self.processed))
            }
            Kind::LocoStop | Kind::PowerOff => {
                self.log.on_stop(f.kind, f.id, now_ns());
                (f.kind == Kind::PowerOff).then_some(Reply::StopConfirmed(f.id))
            }
            Kind::Heartbeat => {
                self.log.on_heartbeat(f.id, now_ns());
                None
            }
        }
    }
}

fn raise_priority() {
    let _ = set_current_thread_priority(ThreadPriority::Os(
        WinAPIThreadPriority::TimeCritical.into(),
    ));
}

/// A peer behind a TCP stream, like JMRI behind its WebSocket.
pub fn run_tcp(stream: TcpStream, mut station: Station) {
    raise_priority();
    let Ok(mut out) = stream.try_clone() else {
        return;
    };
    let mut input = stream;
    let mut buf: FrameBuf = [0; MAX_FRAME];
    while let Ok(f) = frame::read_frame(&mut input, &mut buf) {
        if let Some(r) = station.handle(f)
            && out.write_all(&encode_reply(r)).is_err()
        {
            return;
        }
    }
}

/// A peer behind a UDP socket, like a Z21.
pub fn run_udp(socket: UdpSocket, mut station: Station) {
    raise_priority();
    let mut buf: FrameBuf = [0; MAX_FRAME];
    while let Ok((n, from)) = socket.recv_from(&mut buf) {
        let Some(f) = frame::decode(&buf[..n]) else {
            continue;
        };
        if let Some(r) = station.handle(f) {
            let _ = socket.send_to(&encode_reply(r), from);
        }
    }
}

/// Bytes the fake UART takes from the driver at a time, as from a 16-byte transmit FIFO.
const UART_FIFO: usize = 16;

/// A read later than this after the line's last byte counts as an idle line. Shorter delays are
/// the emulation's own sleep overshoot: the line stays busy and keeps its nominal rate.
const LINE_IDLE_NS: u64 = 2_000_000;

/// A peer at the end of a serial line, emulated by a pipe that drains at the line rate.
///
/// The pipe's buffer stands in for the serial driver's: whatever is in it is ahead of a stop. A
/// frame counts as arrived when the last byte of its FIFO load has left the line, at most 16 byte
/// times after its own last byte. Only stops are confirmed; drive frames get no reply.
pub fn run_serial(mut input: PipeReader, mut out: PipeWriter, mut station: Station, byte_ns: u64) {
    raise_priority();
    let mut chunk = [0u8; UART_FIFO];
    let mut parser = StreamParser::default();
    let mut line_free_ns = 0;
    loop {
        let n = match input.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        let now = now_ns();
        if now > line_free_ns + LINE_IDLE_NS {
            line_free_ns = now;
        }
        line_free_ns += n as u64 * byte_ns;
        sleep_until(line_free_ns);
        parser.push(&chunk[..n]);
        while let Some(f) = parser.next_frame() {
            if let Some(r @ Reply::StopConfirmed(_)) = station.handle(f)
                && out.write_all(&encode_reply(r)).is_err()
            {
                return;
            }
        }
    }
}
