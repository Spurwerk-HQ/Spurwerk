// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The watchdogs over the runtime and the windows (ADR-0011 rule 7).

use std::time::Duration;

use spwk_shared_kernel::api::Timestamp;

use crate::stop::Watched;

/// A look that comes this much too late means that the whole computer stood still, asleep for
/// example.
const STANDSTILL: Duration = Duration::from_secs(1);

/// Finds out which thread is silent for too long.
///
/// A thread is watched from its first sign of life.
#[derive(Clone, Debug, Default)]
pub struct Watchdogs {
    /// From when the silence of each thread counts, in the order of [`Watched::ALL`].
    alive_at: [Option<Timestamp>; Watched::ALL.len()],
    looks_at: Option<Timestamp>,
}

impl Watchdogs {
    /// Returns the thread that is silent for too long at `now`; `heard` tells when each last gave a
    /// sign of life.
    ///
    /// Has to be called again at [`looks_at`](Self::looks_at) at the latest.
    pub fn look(
        &mut self,
        now: Timestamp,
        heard: impl Fn(Watched) -> Option<Timestamp>,
    ) -> Option<Watched> {
        let looked_for = self.looks_at.take();
        let stood_still = looked_for.is_some_and(|end| now.since(end) > STANDSTILL);
        let mut silent = None;
        for (thread, alive_at) in Watched::ALL.into_iter().zip(&mut self.alive_at) {
            *alive_at = heard(thread).max(*alive_at);
            let Some(since) = alive_at else {
                continue;
            };
            if stood_still {
                *since = now;
            }
            let is_silent = now.since(*since) >= thread.limit();
            if is_silent {
                silent = silent.or(Some(thread));
            }
            // A thread that is silent already is looked at again, because it can come back.
            let counts_from = if is_silent { now } else { *since };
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
    use super::*;

    const RUNTIME: Watched = Watched::Runtime;
    const WINDOWS: Watched = Watched::Windows;

    fn at(milliseconds: u64) -> Timestamp {
        Timestamp::from_start(Duration::from_millis(milliseconds))
    }

    /// The signs of life of the runtime and of the windows.
    fn heard(runtime: u64, windows: u64) -> impl Fn(Watched) -> Option<Timestamp> {
        move |thread| match thread {
            RUNTIME => Some(at(runtime)),
            WINDOWS => Some(at(windows)),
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
            let sign = |thread| (thread == silent).then_some(at(500));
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
        assert_eq!(watchdogs.look(at(0), heard(0, 0)), None);
        assert_eq!(watchdogs.look(at(1000), heard(0, 1000)), Some(RUNTIME));
        assert_eq!(watchdogs.looks_at(), Some(at(2000)));
        assert_eq!(watchdogs.look(at(1100), heard(0, 1100)), Some(RUNTIME));
    }

    #[test]
    fn a_thread_that_came_back_is_watched_as_before() {
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(0), heard(0, 0)), None);
        assert_eq!(watchdogs.look(at(1000), heard(0, 1000)), Some(RUNTIME));
        assert_eq!(watchdogs.look(at(2000), heard(1500, 2000)), None);
        assert_eq!(watchdogs.looks_at(), Some(at(2500)));
        assert_eq!(watchdogs.look(at(2500), heard(1500, 2500)), Some(RUNTIME));
    }

    #[test]
    fn a_computer_that_stood_still_gives_every_thread_its_whole_limit_again() {
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(0), heard(0, 0)), None);
        assert_eq!(watchdogs.look(at(2001), heard(0, 0)), None);
        assert_eq!(watchdogs.looks_at(), Some(at(3001)));
        assert_eq!(watchdogs.look(at(3001), heard(0, 3001)), Some(RUNTIME));
    }

    #[test]
    fn a_look_that_is_a_little_late_still_finds_a_silent_thread() {
        let mut watchdogs = Watchdogs::default();
        assert_eq!(watchdogs.look(at(0), heard(0, 0)), None);
        assert_eq!(watchdogs.look(at(2000), heard(0, 2000)), Some(RUNTIME));
    }
}
