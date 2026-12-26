// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The priority of the threads of the emergency stop (ADR-0011 rule 3).

#[cfg(target_os = "linux")]
use std::ops::RangeInclusive;

use thread_priority::Error;
use thread_priority::ThreadPriority;
#[cfg(target_os = "linux")]
use thread_priority::ThreadPriorityValue;

/// The priorities that the crate maps to a negative niceness, which is above normal.
#[cfg(target_os = "linux")]
const ABOVE_NORMAL: RangeInclusive<u8> = 50..=99;

/// Raises this thread above normal, as far as the platform allows it without privileges.
///
/// On Windows this is `THREAD_PRIORITY_HIGHEST`, on macOS the highest priority of the thread's own
/// policy and on Linux the lowest negative niceness that the limits of the user permit.
///
/// # Errors
///
/// Returns the refusal of the platform where it allows nothing above normal; the thread then keeps
/// its priority.
pub(super) fn raise() -> Result<(), Error> {
    let outcome = thread_priority::set_current_thread_priority(ThreadPriority::Max);
    #[cfg(target_os = "linux")]
    let outcome = outcome.or_else(raise_to_the_limit);
    outcome
}

/// Takes the best priority that the kernel grants, or passes `refusal` on.
///
/// The kernel refuses every niceness below the limit, so the first one granted is the best.
#[cfg(target_os = "linux")]
fn raise_to_the_limit(refusal: Error) -> Result<(), Error> {
    let is_raised = ABOVE_NORMAL
        .rev()
        .filter_map(|value| ThreadPriorityValue::try_from(value).ok())
        .map(ThreadPriority::Crossplatform)
        .any(|priority| thread_priority::set_current_thread_priority(priority).is_ok());
    if is_raised { Ok(()) } else { Err(refusal) }
}
#[cfg(test)]
#[cfg(target_os = "linux")]
mod tests {
    use std::fs;
    use std::thread;

    use super::*;

    /// The niceness of this thread, field 19 of `/proc/<pid>/stat` in proc(5).
    fn niceness() -> i32 {
        let stat = fs::read_to_string("/proc/thread-self/stat").unwrap();
        // The name in parentheses may hold blanks; the third field follows it.
        let (_name, fields) = stat.rsplit_once(") ").unwrap();
        fields.split(' ').nth(16).unwrap().parse().unwrap()
    }

    /// The lowest niceness that the limits of the user allow, `RLIMIT_NICE` in getrlimit(2).
    fn lowest_permitted() -> i32 {
        let limits = fs::read_to_string("/proc/thread-self/limits").unwrap();
        let line = limits
            .lines()
            .find_map(|line| line.strip_prefix("Max nice priority"));
        let soft = line.unwrap().split_whitespace().next().unwrap();
        soft.parse().map_or(-20, |limit: i32| 20 - limit.min(40))
    }

    #[test]
    fn a_thread_gets_the_lowest_niceness_that_the_user_may_ask_for() {
        let (before, outcome, after) = thread::spawn(|| (niceness(), raise(), niceness()))
            .join()
            .unwrap();
        let lowest = lowest_permitted();
        if outcome.is_ok() {
            // With `CAP_SYS_NICE` the limit does not count.
            assert!(after == lowest || after == -20, "{after}, limit {lowest}");
            assert!(after < 0, "{after}");
        } else {
            assert_eq!(after, before);
            assert!(lowest >= 0, "{lowest}");
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn a_thread_may_be_raised_without_privileges() {
        assert_eq!(std::thread::spawn(raise).join().unwrap(), Ok(()));
    }
}

#[cfg(all(test, windows))]
mod tests {
    use thread_priority::WinAPIThreadPriority;

    use super::*;

    #[test]
    fn a_thread_is_raised_to_the_highest_level_of_its_class() {
        let raised = std::thread::spawn(|| {
            raise().unwrap();
            thread_priority::get_current_thread_priority().unwrap()
        });
        let highest = ThreadPriority::Os(WinAPIThreadPriority::Highest.into());
        assert_eq!(raised.join().unwrap(), highest);
    }
}
