// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The emergency-stop latch on a thread of its own (ADR-0011 rules 2, 3 and 7).
//!
//! Every input has a slot of its own that holds the trial it triggered, and every lane a slot the
//! latch fills without waiting; inputs, watchdogs and lanes meet only in atomics and unparks, so no
//! lock or queue is shared with other work. A trigger while latched is ignored, so triggers are
//! idempotent.

use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, Thread};

use crate::clock::{now_ns, park_until};
use crate::lane::LaneSlot;
use crate::priority::Priority;
use crate::timer::{self, LatchTimer, Waker};

/// One input's channel into the latch.
pub struct InputSlot {
    pending: AtomicU64,
    at_ns: AtomicU64,
}

impl InputSlot {
    pub fn new() -> Self {
        Self {
            pending: AtomicU64::new(0),
            at_ns: AtomicU64::new(0),
        }
    }
}

/// A thread whose heartbeat the latch watches.
pub struct Watched {
    pub limit_ns: u64,
    last_ns: AtomicU64,
    armed_trial: AtomicU64,
    max_gap_ns: AtomicU64,
}

impl Watched {
    pub fn new(limit_ns: u64) -> Self {
        Self {
            limit_ns,
            last_ns: AtomicU64::new(now_ns()),
            armed_trial: AtomicU64::new(0),
            max_gap_ns: AtomicU64::new(0),
        }
    }

    /// Records a heartbeat of the watched thread.
    pub fn beat(&self) {
        let now = now_ns();
        let last = self.last_ns.swap(now, Ordering::SeqCst);
        self.max_gap_ns
            .fetch_max(now.saturating_sub(last), Ordering::Relaxed);
    }

    /// Lets the watchdog trigger the stop of `trial` once the heartbeat is missed.
    pub fn arm(&self, trial: u64) {
        self.armed_trial.store(trial, Ordering::SeqCst);
    }

    pub fn disarm(&self) {
        self.armed_trial.store(0, Ordering::SeqCst);
    }

    /// The longest gap between two heartbeats so far.
    pub fn max_gap_ns(&self) -> u64 {
        self.max_gap_ns.load(Ordering::Relaxed)
    }
}

/// What the latch recorded about its last trigger.
#[derive(Default)]
pub struct TriggerRecord {
    pub trial: AtomicU64,
    /// The input's time, or for a watchdog the moment the heartbeat was overdue.
    pub input_ns: AtomicU64,
    /// When the latch thread latched it.
    pub latched_ns: AtomicU64,
    /// When the stop was in every lane's slot.
    pub handed_ns: AtomicU64,
    /// Triggers that arrived while latched.
    pub ignored: AtomicU64,
}

/// How punctual the latch's own timed work was.
#[derive(Default)]
pub struct Punctuality {
    /// Heartbeats issued to the lanes.
    pub heartbeats: AtomicU64,
    /// Sum and maximum of the time between a heartbeat's due time and its issue.
    pub late_sum_ns: AtomicU64,
    pub late_max_ns: AtomicU64,
}

/// The latch, shared by its thread, its inputs and the harness.
pub struct Latch {
    pub inputs: Vec<Arc<InputSlot>>,
    pub watched: Vec<Arc<Watched>>,
    pub lanes: Vec<Arc<LaneSlot>>,
    pub record: TriggerRecord,
    pub punctuality: Punctuality,
    heartbeat_period_ns: u64,
    /// The timer thread's slot when the latch waits on a high-resolution timer.
    waker: Option<Arc<Waker>>,
    thread: OnceLock<Thread>,
    state: AtomicU64,
}

impl Latch {
    pub fn new(
        inputs: Vec<Arc<InputSlot>>,
        watched: Vec<Arc<Watched>>,
        lanes: Vec<Arc<LaneSlot>>,
        heartbeat_period_ns: u64,
        timer: LatchTimer,
    ) -> Self {
        Self {
            inputs,
            watched,
            lanes,
            record: TriggerRecord::default(),
            punctuality: Punctuality::default(),
            heartbeat_period_ns,
            waker: (timer == LatchTimer::HighResolution).then(|| Arc::new(Waker::default())),
            thread: OnceLock::new(),
            state: AtomicU64::new(0),
        }
    }

    /// Triggers the stop of `trial` from input `input`; returns at once.
    pub fn trigger(&self, input: usize, trial: u64) {
        let Some(slot) = self.inputs.get(input) else {
            return;
        };
        slot.at_ns.store(now_ns(), Ordering::SeqCst);
        slot.pending.store(trial, Ordering::SeqCst);
        if let Some(t) = self.thread.get() {
            t.unpark();
        }
    }

    /// The latched trial, 0 when released.
    pub fn latched(&self) -> u64 {
        self.state.load(Ordering::SeqCst)
    }

    /// Releases the latch: an explicit user action in the app, the harness here.
    pub fn release(&self) {
        self.state.store(0, Ordering::SeqCst);
        for lane in &self.lanes {
            lane.stop_trial.store(0, Ordering::SeqCst);
            lane.unpark();
        }
    }

    fn fire(&self, trial: u64, input_ns: u64) {
        if self
            .state
            .compare_exchange(0, trial, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            self.record.ignored.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let latched = now_ns();
        for lane in &self.lanes {
            lane.handed_ns.store(now_ns(), Ordering::SeqCst);
            lane.stop_trial.store(trial, Ordering::SeqCst);
            lane.unpark();
        }
        let r = &self.record;
        r.trial.store(trial, Ordering::SeqCst);
        r.input_ns.store(input_ns, Ordering::SeqCst);
        r.latched_ns.store(latched, Ordering::SeqCst);
        r.handed_ns.store(now_ns(), Ordering::SeqCst);
    }

    fn run(&self) {
        let mut next_heartbeat = now_ns() + self.heartbeat_period_ns;
        loop {
            for slot in &self.inputs {
                let trial = slot.pending.swap(0, Ordering::SeqCst);
                if trial != 0 {
                    self.fire(trial, slot.at_ns.load(Ordering::SeqCst));
                }
            }
            let now = now_ns();
            let mut wake = next_heartbeat;
            for w in &self.watched {
                let trial = w.armed_trial.load(Ordering::SeqCst);
                if trial == 0 {
                    continue;
                }
                let deadline = w.last_ns.load(Ordering::SeqCst) + w.limit_ns;
                if now > deadline {
                    w.disarm();
                    self.fire(trial, deadline);
                } else {
                    wake = wake.min(deadline + 1);
                }
            }
            if now >= next_heartbeat {
                let late = now - next_heartbeat;
                let p = &self.punctuality;
                p.heartbeats.fetch_add(1, Ordering::Relaxed);
                p.late_sum_ns.fetch_add(late, Ordering::Relaxed);
                p.late_max_ns.fetch_max(late, Ordering::Relaxed);
                for lane in &self.lanes {
                    lane.heartbeat_due_ns
                        .store(next_heartbeat, Ordering::SeqCst);
                    lane.unpark();
                }
                next_heartbeat += self.heartbeat_period_ns;
                if next_heartbeat <= now {
                    next_heartbeat = now + self.heartbeat_period_ns;
                }
                wake = wake.min(next_heartbeat);
            }
            match &self.waker {
                Some(w) => {
                    w.request(wake);
                    thread::park();
                }
                None => park_until(wake),
            }
        }
    }
}

/// Starts the latch thread, and its timer thread when it waits on a high-resolution timer.
pub fn spawn(latch: Arc<Latch>, priority: Priority) -> io::Result<()> {
    thread::Builder::new()
        .name("latch".into())
        .spawn(move || {
            priority.apply();
            let me = thread::current();
            let _ = latch.thread.set(me.clone());
            if let Some(w) = &latch.waker
                && let Err(e) = timer::spawn(Arc::clone(w), me, priority)
            {
                eprintln!("latch timer not started: {e}");
                return;
            }
            latch.run();
        })
        .map(drop)
}
