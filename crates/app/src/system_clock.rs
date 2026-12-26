// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The time of the computer for the domain.

use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

use crate::system_clock::moment::Moment;

#[cfg_attr(unix, path = "system_clock/unix.rs")]
#[cfg_attr(not(unix), path = "system_clock/other.rs")]
mod moment;

/// Counts from its creation, unaffected by changes of the date and the time of day. The time during
/// which the computer sleeps counts too, so that a watchdog sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SystemClock {
    start: Moment,
}

impl SystemClock {
    pub(crate) fn new() -> Self {
        Self {
            start: Moment::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_start(self.start.elapsed())
    }
}
