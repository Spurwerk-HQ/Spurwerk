// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests that draw with the graphics of the computer.

use std::sync::Mutex;
use std::sync::PoisonError;

/// Runs `draw` while no other test of this process draws.
///
/// The shader converter of Windows (`dxilconv.dll`) crashes when several devices use it at once.
pub fn draw_alone<T>(draw: impl FnOnce() -> T) -> T {
    static GRAPHICS: Mutex<()> = Mutex::new(());
    let _guard = GRAPHICS.lock().unwrap_or_else(PoisonError::into_inner);
    draw()
}

#[cfg(test)]
mod tests {
    use std::panic::catch_unwind;
    use std::sync::atomic::AtomicUsize;
    use std::sync::atomic::Ordering;
    use std::thread;

    use super::*;

    #[test]
    fn only_one_test_draws_at_a_time() {
        let drawing = AtomicUsize::new(0);
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    draw_alone(|| {
                        assert_eq!(drawing.fetch_add(1, Ordering::SeqCst), 0);
                        thread::yield_now();
                        drawing.fetch_sub(1, Ordering::SeqCst);
                    });
                });
            }
        });
    }

    #[test]
    fn a_failed_comparison_does_not_stop_the_next_one() {
        assert!(catch_unwind(|| draw_alone(|| panic!("differs"))).is_err());
        assert_eq!(draw_alone(|| 1), 1);
    }
}
