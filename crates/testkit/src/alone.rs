// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests that must not run beside others of their kind.

use std::sync::Mutex;
use std::sync::PoisonError;

/// Runs `draw` while no other test of this process draws.
///
/// The shader converter of Windows (`dxilconv.dll`) crashes when several devices use it at once.
pub fn draw_alone<T>(draw: impl FnOnce() -> T) -> T {
    static GRAPHICS: Mutex<()> = Mutex::new(());
    alone(&GRAPHICS, draw)
}

/// Runs `measure` while no other test of this process measures a time or loads the processors to
/// measure one.
pub fn measure_alone<T>(measure: impl FnOnce() -> T) -> T {
    static PROCESSORS: Mutex<()> = Mutex::new(());
    alone(&PROCESSORS, measure)
}

fn alone<T>(owner: &Mutex<()>, test: impl FnOnce() -> T) -> T {
    let _guard = owner.lock().unwrap_or_else(PoisonError::into_inner);
    test()
}

#[cfg(test)]
mod tests {
    use std::panic::catch_unwind;
    use std::sync::atomic::AtomicUsize;
    use std::sync::atomic::Ordering;
    use std::thread;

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
        assert!(catch_unwind(|| draw_alone(|| panic!("differs"))).is_err());
        assert_eq!(draw_alone(|| 1), 1);
    }
}
