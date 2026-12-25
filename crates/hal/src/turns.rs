// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Who may command: the user, or the emergency stop.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

/// Counts the changes between free operation and the emergency stop, so that whatever was asked for
/// before a stop stays void after its release.
#[derive(Debug, Default)]
pub struct Turns(
    /// Even in free operation and odd during a stop.
    AtomicU64,
);

/// One stretch of free operation, or one stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turn(u64);

impl Turns {
    /// The present turn.
    #[must_use]
    pub fn now(&self) -> Turn {
        Turn(self.0.load(Ordering::SeqCst))
    }

    /// Begins the turn of a stop, unless it is that already.
    pub fn begin_stop(&self) {
        self.0.fetch_or(1, Ordering::SeqCst);
    }

    /// Ends the turn of a stop, if it is one. Only one thread ends stops.
    pub fn end_stop(&self) {
        if !self.now().is_free() {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// Makes everything void that belongs to the present turn, without a change between a stop and
    /// free operation.
    pub fn void(&self) {
        self.0.fetch_add(2, Ordering::SeqCst);
    }
}

impl Turn {
    /// Whether no stop has it.
    #[must_use]
    pub const fn is_free(self) -> bool {
        self.0.is_multiple_of(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_operation_after_a_stop_is_another_turn() {
        let turns = Turns::default();
        let before = turns.now();
        turns.end_stop();
        assert_eq!(turns.now(), before, "there is no stop to end");
        turns.begin_stop();
        let stop = turns.now();
        assert!(!stop.is_free());
        turns.begin_stop();
        assert_eq!(turns.now(), stop, "it is the same stop");
        turns.end_stop();
        assert!(turns.now().is_free());
        assert_ne!(turns.now(), before);
    }

    #[test]
    fn voiding_leaves_a_stop_and_free_operation_as_they_are() {
        let turns = Turns::default();
        for _ in 0..2 {
            let before = turns.now();
            turns.void();
            assert_ne!(turns.now(), before);
            assert_eq!(turns.now().is_free(), before.is_free());
            turns.begin_stop();
        }
    }
}
