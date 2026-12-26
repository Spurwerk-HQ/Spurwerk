// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests that must not run beside others of their kind.

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

/// How often a waiting test looks whether it is its turn.
const POLL: Duration = Duration::from_millis(1);

/// Runs `draw` while no other test of this process draws.
///
/// The shader converter of Windows (`dxilconv.dll`) crashes when several devices use it at once.
pub fn draw_alone<T>(draw: impl FnOnce() -> T) -> T {
    static GRAPHICS: AtomicBool = AtomicBool::new(false);
    let _turn = Turn::take(&GRAPHICS);
    draw()
}

/// Runs `measure` while no other test of this process measures a time or loads the processors to
/// measure one.
pub fn measure_alone<T>(measure: impl FnOnce() -> T) -> T {
    static PROCESSORS: AtomicBool = AtomicBool::new(false);
    let _turn = Turn::take(&PROCESSORS);
    measure()
}

/// The turn of one test, which ends also when the test fails. A lock would be poisoned then.
struct Turn(&'static AtomicBool);

impl Turn {
    fn take(is_taken: &'static AtomicBool) -> Self {
        while is_taken.swap(true, Ordering::Acquire) {
            thread::sleep(POLL);
        }
        Self(is_taken)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;

    use super::*;

    #[test]
    fn only_one_test_runs_at_a_time() {
        let running = AtomicUsize::new(0);
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    measure_alone(|| {
                        assert_eq!(running.fetch_add(1, Ordering::SeqCst), 0);
                        thread::yield_now();
                        running.fetch_sub(1, Ordering::SeqCst);
                    });
                });
            }
        });
    }

    #[test]
    fn a_failed_test_does_not_stop_the_next_one() {
        let failed = thread::spawn(|| draw_alone(|| panic!("differs")));
        assert!(failed.join().is_err());
        assert_eq!(draw_alone(|| 1), 1);
    }
}
