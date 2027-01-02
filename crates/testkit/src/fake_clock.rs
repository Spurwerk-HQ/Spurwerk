// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A clock that a test sets.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;

use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

/// A clock that stands still until a test moves it; its clones show the same time.
#[derive(Clone, Debug, Default)]
pub struct FakeClock {
    milliseconds: Arc<AtomicU64>,
}

impl FakeClock {
    /// Moves the clock on by whole milliseconds.
    pub fn advance(&self, wait: Duration) {
        let wait = u64::try_from(wait.as_millis()).unwrap_or(u64::MAX);
        self.milliseconds.fetch_add(wait, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_start(Duration::from_millis(
            self.milliseconds.load(Ordering::SeqCst),
        ))
    }
}
