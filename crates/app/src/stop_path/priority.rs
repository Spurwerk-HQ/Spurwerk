// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The priority of the threads of the emergency stop (ADR-0011 rule 3).

use thread_priority::Error;
use thread_priority::ThreadPriority;

/// Raises this thread above normal, as far as the platform allows it without privileges.
///
/// On Windows this is `THREAD_PRIORITY_HIGHEST` and on macOS the highest priority of the
/// thread's own policy. Linux refuses it unless the limits of the user allow a negative
/// niceness; the thread then stays as it is.
pub(super) fn raise() -> Result<(), Error> {
    thread_priority::set_current_thread_priority(ThreadPriority::Max)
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
