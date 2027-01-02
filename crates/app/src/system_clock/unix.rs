// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A moment on the clock of the kernel that goes on while the computer sleeps. `Instant` stands
//! still meanwhile.

use std::time::Duration;

use rustix::time::ClockId;
use rustix::time::clock_gettime;

/// `CLOCK_MONOTONIC` leaves the time asleep out on Linux.
#[cfg(target_os = "linux")]
const CLOCK: ClockId = ClockId::Boottime;
/// `CLOCK_MONOTONIC` counts the time asleep on macOS.
#[cfg(not(target_os = "linux"))]
const CLOCK: ClockId = ClockId::Monotonic;

/// The time since an unspecified moment before the start of the program.
#[derive(Clone, Copy, Debug)]
pub(super) struct Moment(Duration);

impl Moment {
    pub(super) fn now() -> Self {
        // The clock never shows a time before zero, the only one that does not fit.
        Self(Duration::try_from(clock_gettime(CLOCK)).unwrap_or_default())
    }

    pub(super) fn elapsed(self) -> Duration {
        Self::now().0.saturating_sub(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "linux")]
    fn it_is_the_uptime_of_the_kernel_which_counts_the_time_asleep() {
        /// The kernel gives the uptime in steps of ten milliseconds.
        const STEP: Duration = Duration::from_millis(10);
        let uptime = || {
            let text = std::fs::read_to_string("/proc/uptime").unwrap();
            let seconds = text.split(' ').next().unwrap();
            Duration::from_secs_f64(seconds.parse().unwrap())
        };
        let before = uptime();
        let now = Moment::now().0;
        let after = uptime();
        assert!(now + STEP >= before && now <= after + STEP, "{now:?}");
    }

    #[test]
    fn it_moves_on() {
        let start = Moment::now();
        let wait = Duration::from_millis(5);
        std::thread::sleep(wait);
        assert!(start.elapsed() >= wait);
    }
}
