// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Summaries of measured times.

use std::time::Duration;

/// Median, 99th percentile and greatest of a list of nanoseconds, in microseconds.
pub struct Summary {
    pub median: f64,
    pub p99: f64,
    pub max: f64,
}

pub fn summary(mut nanos: Vec<u64>) -> Summary {
    nanos.sort_unstable();
    let at = |share: usize| {
        let index = (nanos.len() * share / 100).min(nanos.len().saturating_sub(1));
        nanos.get(index).copied().unwrap_or(0) as f64 / 1000.0
    };
    Summary { median: at(50), p99: at(99), max: at(100) }
}

pub fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.1} | {:.1} | {:.1}", self.median, self.p99, self.max)
    }
}
