// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A moment that threads hand each other without a lock.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::clock::Timestamp;

/// Holds a moment or none, to the nanosecond.
#[derive(Debug, Default)]
pub struct TimeSlot(
    /// The nanoseconds since the start of the clock, and one, or 0 without a moment.
    AtomicU64,
);

impl TimeSlot {
    /// Keeps `at` unless a moment is there already.
    pub fn fill(&self, at: Timestamp) {
        let (order, code) = (Ordering::SeqCst, encode(at));
        let _is_first = self.0.compare_exchange(0, code, order, order).is_ok();
    }

    /// Puts `at` there and returns what was there before.
    pub fn replace(&self, at: Option<Timestamp>) -> Option<Timestamp> {
        decode(self.0.swap(at.map_or(0, encode), Ordering::SeqCst))
    }

    /// Returns what is there.
    pub fn get(&self) -> Option<Timestamp> {
        decode(self.0.load(Ordering::SeqCst))
    }
}

fn encode(at: Timestamp) -> u64 {
    let nanoseconds = at.since(Timestamp::default()).as_nanos();
    let code = u64::try_from(nanoseconds).unwrap_or(u64::MAX);
    code.saturating_add(1)
}

fn decode(code: u64) -> Option<Timestamp> {
    let since = Duration::from_nanos(code.checked_sub(1)?);
    Some(Timestamp::from_start(since))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_of_the_clock_is_a_moment_and_an_empty_slot_is_none() {
        let slot = TimeSlot::default();
        assert_eq!(slot.get(), None);
        let start = Timestamp::default();
        assert_eq!(slot.replace(Some(start)), None);
        assert_eq!(slot.get(), Some(start));
        assert_eq!(slot.replace(None), Some(start));
        assert_eq!(slot.get(), None);
    }

    #[test]
    fn filling_keeps_the_first_moment() {
        let slot = TimeSlot::default();
        let first = Timestamp::from_start(Duration::from_nanos(1));
        slot.fill(first);
        slot.fill(first.after(Duration::from_nanos(1)));
        assert_eq!(slot.get(), Some(first));
    }
}
