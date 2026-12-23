// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ends a call that used up its time: advances the engine's epoch once the guest itself has run
//! for longer than its budget. Sleeps while no guest runs.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

use wasmtime::Engine;

/// How often a running guest's time is compared with its budget.
const CHECK: Duration = Duration::from_millis(1);
/// `started` while no guest runs.
const PAUSED: u64 = u64::MAX;

struct Shared {
    base: Instant,
    /// Nanoseconds since `base` at which the guest last went on, or `PAUSED`.
    started: AtomicU64,
    used: AtomicU64,
    limit: AtomicU64,
    parked: AtomicBool,
}

impl Shared {
    fn now(&self) -> u64 {
        u64::try_from(self.base.elapsed().as_nanos()).unwrap_or(PAUSED - 1)
    }
}

pub struct Ticker {
    shared: Arc<Shared>,
    thread: Thread,
}

impl Ticker {
    pub fn new(engine: Engine) -> Self {
        let shared = Arc::new(Shared {
            base: Instant::now(),
            started: AtomicU64::new(PAUSED),
            used: AtomicU64::new(0),
            limit: AtomicU64::new(u64::MAX),
            parked: AtomicBool::new(false),
        });
        let watched = Arc::clone(&shared);
        let handle = thread::spawn(move || {
            let mut idle = 0;
            loop {
                let started = watched.started.load(Ordering::SeqCst);
                if started != PAUSED {
                    idle = 0;
                    let used = watched.used.load(Ordering::SeqCst) + watched.now().saturating_sub(started);
                    if used > watched.limit.load(Ordering::SeqCst) {
                        engine.increment_epoch();
                    }
                } else if idle < 100 {
                    idle += 1;
                } else {
                    watched.parked.store(true, Ordering::SeqCst);
                    if watched.started.load(Ordering::SeqCst) == PAUSED {
                        thread::park();
                    }
                    watched.parked.store(false, Ordering::SeqCst);
                    idle = 0;
                }
                thread::sleep(CHECK);
            }
        });
        Self { shared, thread: handle.thread().clone() }
    }

    /// Starts a new budget and lets the guest's time run.
    pub fn begin(&self, limit: Duration) {
        self.shared.used.store(0, Ordering::SeqCst);
        self.shared.limit.store(u64::try_from(limit.as_nanos()).unwrap_or(u64::MAX), Ordering::SeqCst);
        self.resume();
    }

    pub fn resume(&self) {
        self.shared.started.store(self.shared.now(), Ordering::SeqCst);
        if self.shared.parked.load(Ordering::SeqCst) {
            self.thread.unpark();
        }
    }

    pub fn pause(&self) {
        let started = self.shared.started.swap(PAUSED, Ordering::SeqCst);
        if started != PAUSED {
            self.shared.used.fetch_add(self.shared.now().saturating_sub(started), Ordering::SeqCst);
        }
    }
}