// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the thread of one priority lane does next.

use std::mem;
use std::time::Duration;

use spwk_hal::api::CONNECTION_LIMIT;
use spwk_hal::api::Confirmation;
use spwk_shared_kernel::api::Timestamp;

use crate::stop::LaneProgress;
use crate::stop::StopNumber;

/// How long the lane waits for a confirmation before it writes the stop again.
pub const REPEAT_PAUSE: Duration = Duration::from_millis(100);

/// What the thread of a lane does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneStep {
    /// Takes the connection from the queue.
    Hold,
    /// Writes the stop.
    Write,
    /// Looks for a confirmation until then.
    AwaitUntil(Timestamp),
    /// Looks for a sign of the peer, without an end.
    Await,
    /// Gives the connection back to the queue.
    Release,
    /// Waits until the latch wakes it.
    Rest,
}

/// The last stop that the latch had. A lane owes it to its peer whether or not the user has
/// released it since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopOrder {
    /// The latch still has it.
    Active(StopNumber),
    /// The user has released it.
    Released(StopNumber),
}

impl StopOrder {
    /// The stop.
    #[must_use]
    pub const fn number(self) -> StopNumber {
        match self {
            Self::Active(number) | Self::Released(number) => number,
        }
    }
}

/// What a lane has heard of its peer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard {
    /// Whether the peer has confirmed the stop since the lane took the connection.
    pub confirmation: Confirmation,
    /// When it last answered anything.
    pub at: Timestamp,
}

/// Follows the stop at one backend.
#[derive(Clone, Copy, Debug, Default)]
pub struct LaneDuty {
    held: Option<Held>,
    /// The last stop that the peer has confirmed and the user has released.
    done: Option<StopNumber>,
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
    /// Says what comes next, with the last `order` of the latch and what the lane has `heard`.
    ///
    /// A stop that the peer has not confirmed stays with the lane after its release, so that the
    /// peer gets it once it answers again (ADR-0011 rule 11).
    pub fn next(&mut self, order: Option<StopOrder>, heard: Heard, now: Timestamp) -> LaneStep {
        let Some(order) = order.filter(|order| self.done != Some(order.number())) else {
            return LaneStep::Rest;
        };
        let number = order.number();
        let held = match &mut self.held {
            Some(held) if held.number == number => held,
            _ => {
                self.held = Some(Held::new(number, now));
                return LaneStep::Hold;
            }
        };
        let ends_at = held.since.max(heard.at).after(CONNECTION_LIMIT);
        let has_come_back = held.progress == LaneProgress::Lost && now < ends_at;
        if mem::take(&mut self.is_renewed) || has_come_back {
            *held = Held::new(number, now);
            return LaneStep::Hold;
        }
        if heard.confirmation == Confirmation::Received && held.progress != LaneProgress::Sending {
            held.progress = LaneProgress::Confirmed;
        }
        if held.progress == LaneProgress::Confirmed {
            if matches!(order, StopOrder::Active(_)) {
                return LaneStep::Rest;
            }
            self.held = None;
            self.done = Some(number);
            return LaneStep::Release;
        }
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

    /// Whether the lane has a stop that the connection has not taken yet. Nothing else may be
    /// written before it.
    #[must_use]
    pub fn is_unwritten(&self) -> bool {
        self.held
            .is_some_and(|held| held.progress == LaneProgress::Sending)
    }

    /// The last stop that the lane has or had, and how far it has come.
    #[must_use]
    pub fn progress(&self) -> Option<(StopNumber, LaneProgress)> {
        let held = self.held.map(|held| (held.number, held.progress));
        held.or(self.done.map(|number| (number, LaneProgress::Confirmed)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: StopNumber = StopNumber::FIRST;
    const ACTIVE: Option<StopOrder> = Some(StopOrder::Active(FIRST));
    const RELEASED: Option<StopOrder> = Some(StopOrder::Released(FIRST));

    /// A peer that has not said anything since the start.
    const SILENT: Heard = heard(Confirmation::Missing, 0);
    const CONFIRMED: Heard = heard(Confirmation::Received, 0);

    const fn heard(confirmation: Confirmation, milliseconds: u64) -> Heard {
        let at = at(milliseconds);
        Heard { confirmation, at }
    }

    const fn at(milliseconds: u64) -> Timestamp {
        Timestamp::from_start(Duration::from_millis(milliseconds))
    }

    /// A lane that wrote the first stop at the start.
    fn written() -> LaneDuty {
        let mut duty = LaneDuty::default();
        assert_eq!(duty.next(ACTIVE, SILENT, at(0)), LaneStep::Hold);
        assert!(duty.is_unwritten());
        assert_eq!(duty.next(ACTIVE, SILENT, at(0)), LaneStep::Write);
        duty.note_written();
        assert!(!duty.is_unwritten());
        duty
    }

    #[test]
    fn rests_until_there_is_a_stop() {
        let mut duty = LaneDuty::default();
        assert_eq!(duty.next(None, SILENT, at(0)), LaneStep::Rest);
        assert_eq!(duty.progress(), None);
    }

    #[test]
    fn repeats_the_stop_until_it_is_confirmed() {
        let mut duty = written();
        let next = duty.next(ACTIVE, SILENT, at(1));
        assert_eq!(next, LaneStep::AwaitUntil(at(100)));
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sent)));
        assert_eq!(duty.next(ACTIVE, SILENT, at(100)), LaneStep::Write);
        assert_eq!(duty.next(ACTIVE, CONFIRMED, at(120)), LaneStep::Rest);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Confirmed)));
        assert_eq!(duty.next(RELEASED, CONFIRMED, at(130)), LaneStep::Release);
        assert_eq!(duty.next(RELEASED, CONFIRMED, at(140)), LaneStep::Rest);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Confirmed)));
    }

    #[test]
    fn a_stop_that_was_released_before_the_lane_saw_it_is_delivered_all_the_same() {
        let mut duty = LaneDuty::default();
        assert_eq!(duty.next(RELEASED, SILENT, at(0)), LaneStep::Hold);
        assert_eq!(duty.next(RELEASED, SILENT, at(0)), LaneStep::Write);
        duty.note_written();
        assert_eq!(duty.next(RELEASED, CONFIRMED, at(1)), LaneStep::Release);
        assert_eq!(duty.next(RELEASED, CONFIRMED, at(2)), LaneStep::Rest);
    }

    #[test]
    fn a_connection_that_takes_nothing_is_tried_again_until_it_counts_as_lost() {
        let mut duty = LaneDuty::default();
        assert_eq!(duty.next(ACTIVE, CONFIRMED, at(0)), LaneStep::Hold);
        let mut writes = 0;
        for time in 0..3000 {
            let step = duty.next(ACTIVE, CONFIRMED, at(time));
            writes += u32::from(step == LaneStep::Write);
            assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sending)));
        }
        assert_eq!(writes, 30);
    }

    #[test]
    fn a_silent_peer_counts_as_lost_and_can_still_confirm() {
        let mut duty = written();
        assert_eq!(duty.next(ACTIVE, SILENT, at(2950)), LaneStep::Write);
        let next = duty.next(ACTIVE, SILENT, at(2951));
        assert_eq!(next, LaneStep::AwaitUntil(at(3000)));
        assert_eq!(duty.next(ACTIVE, SILENT, at(3000)), LaneStep::Await);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Lost)));
        assert_eq!(duty.next(ACTIVE, CONFIRMED, at(9000)), LaneStep::Rest);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Confirmed)));
    }

    #[test]
    fn a_peer_that_answers_without_confirming_is_told_again_and_does_not_count_as_lost() {
        let mut duty = written();
        let mut writes = 0;
        for time in 0..10_000 {
            let step = duty.next(ACTIVE, heard(Confirmation::Missing, time), at(time));
            writes += u32::from(step == LaneStep::Write);
        }
        assert_eq!(writes, 99);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sent)));
    }

    #[test]
    fn a_lost_peer_that_answers_again_gets_the_stop_again() {
        let mut duty = written();
        assert_eq!(duty.next(ACTIVE, SILENT, at(3000)), LaneStep::Await);
        let answer = heard(Confirmation::Missing, 4000);
        assert_eq!(duty.next(ACTIVE, answer, at(4001)), LaneStep::Hold);
        assert_eq!(duty.next(ACTIVE, answer, at(4001)), LaneStep::Write);
    }

    #[test]
    fn a_peer_that_never_confirmed_gets_the_stop_after_its_release_too() {
        let mut duty = written();
        assert_eq!(duty.next(ACTIVE, SILENT, at(3000)), LaneStep::Await);
        assert_eq!(duty.next(RELEASED, SILENT, at(4000)), LaneStep::Await);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Lost)));
        duty.renew();
        assert_eq!(duty.next(RELEASED, SILENT, at(5000)), LaneStep::Hold);
        assert_eq!(duty.next(RELEASED, SILENT, at(5000)), LaneStep::Write);
        duty.note_written();
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sent)));
        assert_eq!(duty.next(RELEASED, CONFIRMED, at(5010)), LaneStep::Release);
        assert_eq!(duty.next(RELEASED, CONFIRMED, at(5010)), LaneStep::Rest);
    }

    #[test]
    fn a_confirmed_stop_is_written_again_when_the_connection_returns() {
        let mut duty = written();
        assert_eq!(duty.next(ACTIVE, CONFIRMED, at(10)), LaneStep::Rest);
        duty.renew();
        assert_eq!(duty.next(ACTIVE, CONFIRMED, at(20)), LaneStep::Hold);
        assert!(duty.is_unwritten());
        assert_eq!(duty.next(ACTIVE, SILENT, at(20)), LaneStep::Write);
    }

    #[test]
    fn a_connection_that_changes_without_a_stop_writes_none() {
        let mut duty = LaneDuty::default();
        duty.renew();
        assert_eq!(duty.next(None, SILENT, at(0)), LaneStep::Rest);
    }

    #[test]
    fn a_new_stop_is_written_even_when_the_lane_missed_the_release() {
        for order in [StopOrder::Active, StopOrder::Released] {
            let mut duty = written();
            assert_eq!(duty.next(ACTIVE, CONFIRMED, at(10)), LaneStep::Rest);
            let second = Some(order(FIRST.next()));
            assert_eq!(duty.next(second, SILENT, at(20)), LaneStep::Hold);
            assert_eq!(duty.next(second, SILENT, at(20)), LaneStep::Write);
        }
    }
}
