// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Priority lanes in three designs, and the parts they share.
//!
//! Every design writes the stop as two frames, the locomotive stop before track power off
//! (O-38), repeats it until the peer confirms it, drops queued drive frames from the stop until the
//! release, and writes the latch's connection-watchdog heartbeat on the lane.

pub mod handover;
pub mod mutex;
pub mod single;

use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, OnceLock};
use std::thread::{self, Thread};

use crate::clock::{MS, now_ns, park_until, sleep_until};
use crate::frame::{self, FrameBuf, Kind, MAX_FRAME};
use crate::link::{Feedback, LinkSpec, Wire};
use crate::priority::Priority;

/// The design of the priority lanes in a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Design {
    /// A lane thread and a queue writer share the connection behind a mutex.
    Mutex,
    /// A lane thread of its own takes the connection from the queue writer at a frame boundary.
    Handover,
    /// One writer thread per connection writes both and checks the stop slot before every frame.
    Single,
}

impl Design {
    /// Parses `mutex`, `handover` or `single`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "mutex" => Some(Design::Mutex),
            "handover" => Some(Design::Handover),
            "single" => Some(Design::Single),
            _ => None,
        }
    }
}

/// The latch's slot in one lane, and what the lane recorded for the current trial.
#[derive(Default)]
pub struct LaneSlot {
    /// The trial whose stop the lane must send; 0 once released.
    pub stop_trial: AtomicU64,
    /// Due time of a heartbeat the latch asked for; 0 when none is due.
    pub heartbeat_due_ns: AtomicU64,
    /// The thread the latch wakes.
    pub thread: OnceLock<Thread>,
    /// When the latch put the stop into this slot.
    pub handed_ns: AtomicU64,
    /// When the lane's thread started on it.
    pub picked_ns: AtomicU64,
    /// When the first write of the locomotive stop returned: the stop is in the OS's hands.
    pub wrote_ns: AtomicU64,
    /// When the peer's confirmation arrived.
    pub confirmed_ns: AtomicU64,
    /// No confirmation before the connection counted as lost.
    pub lost: AtomicBool,
    /// Stop writes, repeats included.
    pub writes: AtomicU64,
    /// Queued drive frames dropped after the stop.
    pub dropped: AtomicU64,
}

impl LaneSlot {
    /// Whether the lane holds a stop that is not yet released.
    pub fn stopped(&self) -> bool {
        self.stop_trial.load(Ordering::SeqCst) != 0
    }

    /// Wakes the lane's thread.
    pub fn unpark(&self) {
        if let Some(t) = self.thread.get() {
            t.unpark();
        }
    }

    /// Clears the record before a trial.
    pub fn reset_record(&self) {
        for v in [
            &self.handed_ns,
            &self.picked_ns,
            &self.wrote_ns,
            &self.confirmed_ns,
            &self.writes,
            &self.dropped,
        ] {
            v.store(0, Ordering::SeqCst);
        }
        self.lost.store(false, Ordering::SeqCst);
    }

    fn drop_queue(&self, queue: &Receiver<u64>) {
        let mut n = 0;
        while queue.try_recv().is_ok() {
            n += 1;
        }
        self.dropped.fetch_add(n, Ordering::Relaxed);
    }
}

/// When the stop is repeated and when the connection counts as lost.
#[derive(Clone, Copy, Debug)]
pub struct Repeat {
    pub interval_ns: u64,
    pub lost_after_ns: u64,
}

/// Everything a lane design is built from.
pub struct LaneParts {
    pub spec: LinkSpec,
    pub wire: Wire,
    pub feedback: Arc<Feedback>,
    pub slot: Arc<LaneSlot>,
    pub queue: Receiver<u64>,
    pub priority: Priority,
    pub repeat: Repeat,
}

/// Starts the threads of a lane in the given design.
pub fn spawn(design: Design, parts: LaneParts) -> io::Result<()> {
    match design {
        Design::Mutex => mutex::spawn(parts),
        Design::Handover => handover::spawn(parts),
        Design::Single => single::spawn(parts),
    }
}

fn spawn_named(name: String, f: impl FnOnce() + Send + 'static) -> io::Result<()> {
    thread::Builder::new().name(name).spawn(f).map(drop)
}

/// Writes the two stop frames: the locomotives first, then track power (O-38).
pub fn write_stop(wire: &mut Wire, trial: u64, len: usize) -> io::Result<()> {
    let mut buf: FrameBuf = [0; MAX_FRAME];
    wire.send(frame::encode(&mut buf, Kind::LocoStop, trial, len))?;
    wire.send(frame::encode(&mut buf, Kind::PowerOff, trial, len))
}

/// Writes one connection-watchdog heartbeat.
pub fn write_heartbeat(wire: &mut Wire, due_ns: u64, len: usize) -> io::Result<()> {
    let mut buf: FrameBuf = [0; MAX_FRAME];
    wire.send(frame::encode(&mut buf, Kind::Heartbeat, due_ns, len))
}

/// Writes one queued drive frame.
pub fn write_drive(wire: &mut Wire, seq: u64, len: usize) -> io::Result<()> {
    let mut buf: FrameBuf = [0; MAX_FRAME];
    wire.send(frame::encode(&mut buf, Kind::Drive, seq, len))
}

/// Writes the stop of `trial` and repeats it until the peer confirms it, the connection counts as
/// lost or the latch is released.
pub fn send_stop(
    slot: &LaneSlot,
    trial: u64,
    fb: &Feedback,
    repeat: Repeat,
    mut write: impl FnMut() -> io::Result<()>,
) {
    let start = now_ns();
    slot.picked_ns.store(start, Ordering::SeqCst);
    let lost_at = start + repeat.lost_after_ns;
    loop {
        let written = write().is_ok();
        let now = now_ns();
        if written {
            let _ = slot
                .wrote_ns
                .compare_exchange(0, now, Ordering::SeqCst, Ordering::SeqCst);
        }
        slot.writes.fetch_add(1, Ordering::Relaxed);
        let next = now + repeat.interval_ns;
        loop {
            if fb.confirmed_trial.load(Ordering::SeqCst) >= trial {
                slot.confirmed_ns.store(now_ns(), Ordering::SeqCst);
                return;
            }
            let now = now_ns();
            if now >= lost_at {
                slot.lost.store(true, Ordering::SeqCst);
                return;
            }
            if slot.stop_trial.load(Ordering::SeqCst) != trial {
                return;
            }
            if now >= next {
                break;
            }
            park_until(next.min(lost_at));
        }
    }
}

/// Paces the queue writer and bounds the bytes it leaves below the app.
pub struct Pacer {
    interval_ns: u64,
    next_send_ns: u64,
    window_bytes: Option<u64>,
    line_byte_ns: Option<u64>,
    written: u64,
    line_free_ns: u64,
}

/// Waits shorter than this sleep on a high-resolution timer instead of parking, because a timed
/// park on Windows waits in whole timer ticks.
pub const SHORT_WAIT_NS: u64 = 2 * MS;

impl Pacer {
    pub fn new(spec: &LinkSpec) -> Self {
        Self {
            interval_ns: spec.send_interval_ns,
            next_send_ns: 0,
            window_bytes: spec.window_frames.map(|f| f * spec.frame_len as u64),
            line_byte_ns: spec.line_byte_ns(),
            written: 0,
            line_free_ns: 0,
        }
    }

    /// When the next frame of `len` bytes may be written; `None` while the window waits for the
    /// peer's replies.
    ///
    /// On a serial line the bytes below the app are estimated from the line rate; elsewhere they
    /// are the bytes written minus the bytes the peer reported as processed.
    pub fn ready_at(&self, len: u64, fb: &Feedback) -> Option<u64> {
        let mut at = self.next_send_ns;
        if let Some(window) = self.window_bytes {
            match self.line_byte_ns {
                Some(byte_ns) => {
                    let allowed_ns = window.saturating_sub(len) * byte_ns;
                    at = at.max(self.line_free_ns.saturating_sub(allowed_ns));
                }
                None => {
                    if self.written + len > fb.processed.load(Ordering::SeqCst) + window {
                        return None;
                    }
                }
            }
        }
        Some(at)
    }

    /// Records a written frame of `len` bytes.
    pub fn wrote(&mut self, len: u64) {
        let now = now_ns();
        self.written += len;
        self.next_send_ns = now + self.interval_ns;
        if let Some(byte_ns) = self.line_byte_ns {
            self.line_free_ns = self.line_free_ns.max(now) + len * byte_ns;
        }
    }

    /// Waits until the next frame may be written, for a queue writer that the stop never wakes.
    /// Returns false when the lane stopped meanwhile.
    pub fn wait(&self, len: u64, fb: &Feedback, slot: &LaneSlot) -> bool {
        loop {
            if slot.stopped() {
                return false;
            }
            match self.ready_at(len, fb) {
                Some(at) if at <= now_ns() => return true,
                Some(at) => sleep_until(at),
                None => park_until(now_ns() + 5 * MS),
            }
        }
    }
}
