// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The watchdogs over the runtime and the windows (ADR-0011 rule 7).

use spwk_shared_kernel::api::Timestamp;

use crate::stop::Watched;

/// What is known of a thread that has given a sign of life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Life {
    /// When it gave the last one.
    pub last_at: Timestamp,
    /// Whether it kept to its limit since the last look.
    pub pulse: Pulse,
}

/// Whether a thread kept to its limit between its signs of life.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pulse {
    /// It did.
    #[default]
    Steady,
    /// One came too late.
    Missed,
}

impl Pulse {
    /// The pulse of `thread` between two signs of life that follow each other.
    #[must_use]
    pub fn between(thread: Watched, earlier: Timestamp, later: Timestamp) -> Self {
        if later.since(earlier) >= thread.limit() {
            Self::Missed
        } else {
            Self::Steady
        }
    }
}

/// Finds out which thread is silent for too long.
///
/// A thread is watched from its first sign of life. How late a look comes changes nothing: a
/// computer that slept did not watch over the layout either.
#[derive(Clone, Debug, Default)]
pub struct Watchdogs {
    looks_at: Option<Timestamp>,
}

impl Watchdogs {
    /// Returns the thread that is or was silent for too long at `now`; `life` tells what is known
    /// of each.
    ///
    /// Has to be called again at [`looks_at`](Self::looks_at) at the latest.
    pub fn look(
        &mut self,
        now: Timestamp,
        life: impl Fn(Watched) -> Option<Life>,
    ) -> Option<Watched> {
        self.looks_at = None;
        let mut silent = None;
        for thread in Watched::ALL {
            let Some(Life { last_at, pulse }) = life(thread) else {
                continue;
            };
            let is_silent = Pulse::between(thread, last_at, now) == Pulse::Missed;
            if is_silent || pulse == Pulse::Missed {
                silent = silent.or(Some(thread));
            }
            // A thread that is silent already is looked at again, because it can come back.
            let counts_from = if is_silent { now } else { last_at };
            let limit = counts_from.after(thread.limit());
            self.looks_at = Some(self.looks_at.map_or(limit, |end| end.min(limit)));
        }
        silent
    }

    /// When a silent thread would reach its limit.
    #[must_use]
    pub const fn looks_at(&self) -> Option<Timestamp> {
        self.looks_at
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const RUNTIME: Watched = Watched::Runtime;
    const WINDOWS: Watched = Watched::Windows;

    fn at(milliseconds: u64) -> Timestamp {
        Timestamp::from_start(Duration::from_millis(milliseconds))
    }

    fn steady(milliseconds: u64) -> Life {
        Life {
            last_at: at(milliseconds),
            pulse: Pulse::Steady,
        }
    }

    /// The signs of life of the runtime and of the windows.
    fn heard(runtime: u64, windows: u64) -> impl Fn(Watched) -> Option<Life> {
        move |thread| match thread {
            RUNTIME => Some(steady(runtime)),
            WINDOWS => Some(steady(windows)),
        }
    }

    #[test]
    fn nobody_is_watched_before_the_first_sign_of_life() {
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(9000), |_| None), None);
        assert_eq!(watchdogs.looks_at(), None);
    }

    #[test]
    fn a_silent_thread_is_found_at_its_limit_and_not_before() {
        for (silent, limit) in [(RUNTIME, 1000), (WINDOWS, 3000)] {
            let sign = |thread| (thread == silent).then_some(steady(500));
            let mut watchdogs = Watchdogs::default();
            assert_eq!(watchdogs.look(at(500), sign), None);
            assert_eq!(watchdogs.looks_at(), Some(at(500 + limit)));
            assert_eq!(watchdogs.look(at(499 + limit), sign), None);
            assert_eq!(watchdogs.look(at(500 + limit), sign), Some(silent));
        }
    }

    #[test]
    fn every_sign_of_life_puts_the_limit_off() {
        let mut watchdogs = Watchdogs::default();
        for time in (0..20_000).step_by(900) {
            assert_eq!(watchdogs.look(at(time), heard(time, time)), None);
            assert_eq!(watchdogs.looks_at(), Some(at(time + 1000)));
        }
    }

    #[test]
    fn a_thread_that_stays_silent_is_found_again() {
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(1000), heard(0, 1000)), Some(RUNTIME));
        assert_eq!(watchdogs.looks_at(), Some(at(2000)));
        assert_eq!(watchdogs.look(at(1100), heard(0, 1100)), Some(RUNTIME));
    }

    #[test]
    fn a_thread_that_came_back_is_watched_as_before() {
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(1000), heard(0, 1000)), Some(RUNTIME));
        assert_eq!(watchdogs.look(at(2000), heard(1500, 2000)), None);
        assert_eq!(watchdogs.looks_at(), Some(at(2500)));
        assert_eq!(watchdogs.look(at(2500), heard(1500, 2500)), Some(RUNTIME));
    }

    #[test]
    fn a_sign_of_life_that_came_too_late_does_not_hide_the_silence_before() {
        assert_eq!(Pulse::between(RUNTIME, at(0), at(999)), Pulse::Steady);
        let pulse = Pulse::between(RUNTIME, at(0), at(1001));
        assert_eq!(pulse, Pulse::Missed);
        let life = |thread| {
            let last_at = at(1001);
            (thread == RUNTIME).then_some(Life { last_at, pulse })
        };
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(1002), life), Some(RUNTIME));
        assert_eq!(watchdogs.looks_at(), Some(at(2001)));
    }

    #[test]
    fn a_look_that_is_late_finds_a_silent_thread_and_no_other() {
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(0), heard(0, 0)), None);
        assert_eq!(watchdogs.look(at(5000), heard(4900, 4900)), None);
        assert_eq!(watchdogs.look(at(9000), heard(4900, 8900)), Some(RUNTIME));
    }
}
