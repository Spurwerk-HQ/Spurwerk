// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Time as the domain reads it.

use std::fmt::Debug;
use std::time::Duration;

/// A moment, counted from the start of the program.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(Duration);

impl Timestamp {
    /// The moment `elapsed` after the start of the program.
    #[must_use]
    pub const fn from_start(elapsed: Duration) -> Self {
        Self(elapsed)
    }

    /// The moment `wait` after this one, or the last one that can be counted.
    #[must_use]
    pub const fn after(self, wait: Duration) -> Self {
        Self(self.0.saturating_add(wait))
    }

    /// How long this moment is after `earlier`; nothing when it is before it.
    #[must_use]
    pub const fn since(self, earlier: Self) -> Duration {
        self.0.saturating_sub(earlier.0)
    }
}

/// Tells the time, which never runs backwards.
pub trait Clock: Debug + Send + Sync {
    /// The present moment.
    fn now(&self) -> Timestamp;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_neither_overflow_nor_become_negative() {
        let second = Duration::from_secs(1);
        let start = Timestamp::default();
        assert_eq!(start.after(second).since(start), second);
        assert_eq!(start.since(start.after(second)), Duration::ZERO);
        let end = Timestamp::from_start(Duration::MAX);
        assert_eq!(end.after(second), end);
    }
}
