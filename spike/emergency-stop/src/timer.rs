// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the latch waits for its deadlines: in whole timer ticks, or woken by a timer thread that
//! sleeps the last stretch on a high-resolution timer.
//!
//! `park_timeout` on Windows waits in whole timer ticks (15.6 ms); `thread::sleep` uses a
//! high-resolution waitable timer but cannot be woken early. The timer thread therefore parks until
//! shortly before the deadline and sleeps the rest, then unparks the latch.

use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, Thread};

use crate::clock::{MS, now_ns, park_until, sleep_until};
use crate::priority::Priority;

/// How the latch waits for its next deadline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatchTimer {
    /// A timed park, which ends at the first timer tick after the deadline.
    Tick,
    /// A timer thread that wakes the latch with a high-resolution sleep.
    HighResolution,
}

impl LatchTimer {
    /// Parses `tick` or `hires`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "tick" => Some(LatchTimer::Tick),
            "hires" => Some(LatchTimer::HighResolution),
            _ => None,
        }
    }
}

/// The timer thread's request slot: the deadline it wakes the latch at, 0 for none.
#[derive(Default)]
pub struct Waker {
    deadline_ns: AtomicU64,
    thread: OnceLock<Thread>,
}

/// The coarse park ends this long before the deadline: one timer tick and a margin.
const COARSE_MARGIN_NS: u64 = 20 * MS;

impl Waker {
    /// Asks for a wake-up at `t_ns`, replacing any earlier request.
    pub fn request(&self, t_ns: u64) {
        self.deadline_ns.store(t_ns, Ordering::SeqCst);
        if let Some(t) = self.thread.get() {
            t.unpark();
        }
    }
}

/// Starts the timer thread that unparks `target` at every requested deadline.
pub fn spawn(waker: Arc<Waker>, target: Thread, priority: Priority) -> io::Result<()> {
    thread::Builder::new()
        .name("latch-timer".into())
        .spawn(move || {
            priority.apply();
            let _ = waker.thread.set(thread::current());
            loop {
                let deadline = waker.deadline_ns.load(Ordering::SeqCst);
                if deadline == 0 {
                    thread::park();
                    continue;
                }
                if deadline > now_ns() + COARSE_MARGIN_NS {
                    park_until(deadline - COARSE_MARGIN_NS);
                    continue;
                }
                sleep_until(deadline);
                // A newer request made during the sleep stays in the slot.
                let _ = waker.deadline_ns.compare_exchange(
                    deadline,
                    0,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                );
                target.unpark();
            }
        })
        .map(drop)
}
