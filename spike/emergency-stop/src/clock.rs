// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One monotonic clock that every thread of the spike reads.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

static EPOCH: OnceLock<Instant> = OnceLock::new();

/// Starts the clock; called once before any thread starts.
pub fn start() {
    EPOCH.get_or_init(Instant::now);
}

/// Nanoseconds since [`start`]. `Instant` reads QueryPerformanceCounter on Windows, so values from
/// different threads compare directly.
pub fn now_ns() -> u64 {
    let epoch = EPOCH.get_or_init(Instant::now);
    u64::try_from(epoch.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// Sleeps until the clock reaches `t_ns`; returns at once if it has passed.
pub fn sleep_until(t_ns: u64) {
    let now = now_ns();
    if t_ns > now {
        std::thread::sleep(Duration::from_nanos(t_ns - now));
    }
}

/// Parks the current thread until the clock reaches `t_ns` or another thread unparks it.
pub fn park_until(t_ns: u64) {
    let now = now_ns();
    if t_ns > now {
        std::thread::park_timeout(Duration::from_nanos(t_ns - now));
    }
}

/// Milliseconds as a float, for reports.
pub fn ms(ns: u64) -> f64 {
    ns as f64 / 1e6
}

/// Nanoseconds in one millisecond.
pub const MS: u64 = 1_000_000;
