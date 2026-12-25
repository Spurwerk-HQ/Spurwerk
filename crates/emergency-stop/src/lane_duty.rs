// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the thread of one priority lane does next.

use std::mem;
use std::time::Duration;

use spwk_shared_kernel::api::Timestamp;

use crate::stop::LaneProgress;
use crate::stop::StopNumber;

/// How long the lane waits for a confirmation before it writes the stop again.
pub const REPEAT_PAUSE: Duration = Duration::from_millis(100);

/// How long a peer may leave a stop unconfirmed before its connection counts as lost.
pub const CONNECTION_LIMIT: Duration = Duration::from_secs(3);

/// What the thread of a lane does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneStep {
    /// Takes the connection from the queue.
    Hold,
    /// Writes the stop.
    Write,
    /// Looks for a confirmation until then.
    AwaitUntil(Timestamp),
    /// Looks for a late confirmation, without an end.
    Await,
    /// Gives the connection back to the queue.
    Release,
    /// Waits until the latch wakes it.
    Rest,
}

/// Follows the stop at one backend.
#[derive(Clone, Copy, Debug, Default)]
pub struct LaneDuty {
    held: Option<Held>,
    is_renewed: bool,
}

#[derive(Clone, Copy, Debug)]
struct Held {
    number: StopNumber,
    since: Timestamp,
    writes_at: Timestamp,
    progress: LaneProgress,
}

impl Held {
    const fn new(number: StopNumber, now: Timestamp) -> Self {
        Self {
            number,
            since: now,
            writes_at: now,
            progress: LaneProgress::Sending,
        }
    }
}

impl LaneDuty {
    /// Says what comes next, when the latch has the stop `wanted` and `is_confirmed` tells what
    /// the lane heard since it took the connection.
    ///
    /// A stop that the peer has not confirmed stays with the lane after its release, so that the
    /// peer gets it once it answers again (ADR-0011 rule 11).
    pub fn next(
        &mut self,
        wanted: Option<StopNumber>,
        is_confirmed: bool,
        now: Timestamp,
    ) -> LaneStep {
        let Some(number) = wanted.or(self.held.map(|held| held.number)) else {
            return LaneStep::Rest;
        };
        let held = match &mut self.held {
            Some(held) if held.number == number => held,
            _ => {
                self.held = Some(Held::new(number, now));
                return LaneStep::Hold;
            }
        };
        if mem::take(&mut self.is_renewed) {
            *held = Held::new(number, now);
            return LaneStep::Hold;
        }
        if is_confirmed && held.progress != LaneProgress::Sending {
            held.progress = LaneProgress::Confirmed;
        }
        if held.progress == LaneProgress::Confirmed {
            if wanted.is_some() {
                return LaneStep::Rest;
            }
            self.held = None;
            return LaneStep::Release;
        }
        let ends_at = held.since.after(CONNECTION_LIMIT);
        if now >= ends_at {
            held.progress = LaneProgress::Lost;
            return LaneStep::Await;
        }
        if now >= held.writes_at {
            held.writes_at = now.after(REPEAT_PAUSE);
            return LaneStep::Write;
        }
        LaneStep::AwaitUntil(held.writes_at.min(ends_at))
    }

    /// Notes that the connection took the stop.
    pub const fn note_written(&mut self) {
        if let Some(held) = &mut self.held
            && matches!(held.progress, LaneProgress::Sending)
        {
            held.progress = LaneProgress::Sent;
        }
    }

    /// Begins with the stop that the lane has again, because the connection was lost or returned.
    pub const fn renew(&mut self) {
        self.is_renewed = self.held.is_some();
    }

    /// Whether the lane has nothing left to do for now: it has no stop, or the peer has confirmed
    /// it or counts as lost.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.held.is_none_or(|held| held.progress.is_settled())
    }

    /// The stop that the lane has and how far it has come.
    #[must_use]
    pub fn progress(&self) -> Option<(StopNumber, LaneProgress)> {
        self.held.map(|held| (held.number, held.progress))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: StopNumber = StopNumber::FIRST;

    fn at(milliseconds: u64) -> Timestamp {
        Timestamp::from_start(Duration::from_millis(milliseconds))
    }

    /// A lane that wrote the first stop at the start.
    fn written() -> LaneDuty {
        let mut duty = LaneDuty::default();
        assert_eq!(duty.next(Some(FIRST), false, at(0)), LaneStep::Hold);
        assert_eq!(duty.next(Some(FIRST), false, at(0)), LaneStep::Write);
        duty.note_written();
        duty
    }

    #[test]
    fn rests_until_there_is_a_stop() {
        let mut duty = LaneDuty::default();
        assert_eq!(duty.next(None, false, at(0)), LaneStep::Rest);
        assert_eq!(duty.progress(), None);
    }

    #[test]
    fn repeats_the_stop_until_it_is_confirmed() {
        let mut duty = written();
        let next = duty.next(Some(FIRST), false, at(1));
        assert_eq!(next, LaneStep::AwaitUntil(at(100)));
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sent)));
        assert_eq!(duty.next(Some(FIRST), false, at(100)), LaneStep::Write);
        assert_eq!(duty.next(Some(FIRST), true, at(120)), LaneStep::Rest);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Confirmed)));
        assert_eq!(duty.next(None, true, at(130)), LaneStep::Release);
        assert_eq!(duty.next(None, true, at(140)), LaneStep::Rest);
    }

    #[test]
    fn a_connection_that_takes_nothing_is_tried_again_until_it_counts_as_lost() {
        let mut duty = LaneDuty::default();
        assert_eq!(duty.next(Some(FIRST), true, at(0)), LaneStep::Hold);
        let mut writes = 0;
        for time in 0..3000 {
            let step = duty.next(Some(FIRST), true, at(time));
            writes += u32::from(step == LaneStep::Write);
            assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sending)));
        }
        assert_eq!(writes, 30);
    }

    #[test]
    fn a_silent_peer_counts_as_lost_and_can_still_confirm() {
        let mut duty = written();
        assert_eq!(duty.next(Some(FIRST), false, at(2950)), LaneStep::Write);
        let next = duty.next(Some(FIRST), false, at(2951));
        assert_eq!(next, LaneStep::AwaitUntil(at(3000)));
        assert_eq!(duty.next(Some(FIRST), false, at(3000)), LaneStep::Await);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Lost)));
        assert_eq!(duty.next(Some(FIRST), true, at(9000)), LaneStep::Rest);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Confirmed)));
    }

    #[test]
    fn a_peer_that_never_confirmed_gets_the_stop_after_its_release_too() {
        let mut duty = written();
        assert_eq!(duty.next(Some(FIRST), false, at(3000)), LaneStep::Await);
        assert!(duty.is_settled());
        assert_eq!(duty.next(None, false, at(4000)), LaneStep::Await);
        duty.renew();
        assert_eq!(duty.next(None, false, at(5000)), LaneStep::Hold);
        assert_eq!(duty.next(None, false, at(5000)), LaneStep::Write);
        duty.note_written();
        assert!(!duty.is_settled());
        assert_eq!(duty.next(None, true, at(5010)), LaneStep::Release);
        assert_eq!(duty.next(None, true, at(5010)), LaneStep::Rest);
        assert!(duty.is_settled());
    }

    #[test]
    fn a_confirmed_stop_is_written_again_when_the_connection_returns() {
        let mut duty = written();
        assert_eq!(duty.next(Some(FIRST), true, at(10)), LaneStep::Rest);
        duty.renew();
        assert_eq!(duty.next(Some(FIRST), true, at(20)), LaneStep::Hold);
        assert_eq!(duty.next(Some(FIRST), false, at(20)), LaneStep::Write);
    }

    #[test]
    fn a_connection_that_changes_without_a_stop_writes_none() {
        let mut duty = LaneDuty::default();
        duty.renew();
        assert_eq!(duty.next(None, false, at(0)), LaneStep::Rest);
    }

    #[test]
    fn a_new_stop_is_written_even_when_the_lane_missed_the_release() {
        let mut duty = written();
        assert_eq!(duty.next(Some(FIRST), true, at(10)), LaneStep::Rest);
        let second = Some(FIRST.next());
        assert_eq!(duty.next(second, false, at(20)), LaneStep::Hold);
        assert_eq!(duty.next(second, false, at(20)), LaneStep::Write);
    }
}
