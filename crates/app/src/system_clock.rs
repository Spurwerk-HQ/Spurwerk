// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The time of the computer for the domain.

use std::time::Instant;

use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

/// Counts from its creation, unaffected by changes of the date and the time of day.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub(crate) fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_start(self.start.elapsed())
    }
}
