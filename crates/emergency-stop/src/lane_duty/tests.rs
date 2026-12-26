// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use super::*;

const FIRST: StopNumber = StopNumber::FIRST;
const ACTIVE: Option<StopOrder> = Some(StopOrder::Active(FIRST));
const RELEASED: Option<StopOrder> = Some(StopOrder::Released(FIRST));

/// A peer that has not said anything since the start.
const SILENT: Heard = heard(Confirmation::Missing, 0);
const CONFIRMED: Heard = heard(Confirmation::Received, 0);

const fn heard(confirmation: Confirmation, milliseconds: u64) -> Heard {
    let at = at(milliseconds);
    Heard {
        confirmation,
        at,
        is_clear: true,
    }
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
    duty.note_released();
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
    duty.note_released();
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
    duty.note_change(LinkState::Up);
    assert_eq!(duty.next(RELEASED, SILENT, at(5000)), LaneStep::Hold);
    assert_eq!(duty.next(RELEASED, SILENT, at(5000)), LaneStep::Write);
    duty.note_written();
    assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sent)));
    assert_eq!(duty.next(RELEASED, CONFIRMED, at(5010)), LaneStep::Release);
    duty.note_released();
    assert_eq!(duty.next(RELEASED, CONFIRMED, at(5010)), LaneStep::Rest);
}

#[test]
fn a_confirmed_stop_is_written_again_when_the_connection_returns() {
    let mut duty = written();
    assert_eq!(duty.next(ACTIVE, CONFIRMED, at(10)), LaneStep::Rest);
    duty.note_change(LinkState::Up);
    assert_eq!(duty.next(ACTIVE, CONFIRMED, at(20)), LaneStep::Hold);
    assert!(duty.is_unwritten());
    assert_eq!(duty.next(ACTIVE, SILENT, at(20)), LaneStep::Write);
}

/// The loss may come between the look at the answer and the release.
#[test]
fn a_loss_before_the_release_took_place_keeps_the_debt() {
    let mut duty = written();
    assert_eq!(duty.next(RELEASED, CONFIRMED, at(1)), LaneStep::Release);
    duty.note_change(LinkState::Lost);
    assert_eq!(duty.next(RELEASED, CONFIRMED, at(2)), LaneStep::Await);
    duty.note_change(LinkState::Up);
    assert_eq!(duty.next(RELEASED, CONFIRMED, at(3)), LaneStep::Hold);
    assert_eq!(duty.next(RELEASED, SILENT, at(3)), LaneStep::Write);
}

/// Every repeat would begin the wait for the frame of the queue anew.
#[test]
fn whatever_happens_before_the_first_write_does_not_put_it_off() {
    let mut duty = LaneDuty::default();
    let stalled = Heard {
        is_clear: false,
        ..SILENT
    };
    assert_eq!(duty.next(ACTIVE, stalled, at(0)), LaneStep::Hold);
    duty.note_change(LinkState::Up);
    assert_eq!(duty.next(ACTIVE, stalled, at(20)), LaneStep::Write);
    duty.note_change(LinkState::Up);
    let refused = duty.next(ACTIVE, stalled, at(21));
    assert_eq!(refused, LaneStep::Write, "the connection did not take it");
    duty.note_written();
    assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sent)));
}

#[test]
fn a_stop_that_was_not_written_yet_gives_way_to_the_next_one_without_another_wait() {
    let mut duty = LaneDuty::default();
    assert_eq!(duty.next(RELEASED, SILENT, at(0)), LaneStep::Hold);
    let second = Some(StopOrder::Active(FIRST.next()));
    assert_eq!(duty.next(second, SILENT, at(1)), LaneStep::Write);
    duty.note_written();
    assert_eq!(duty.progress(), Some((FIRST.next(), LaneProgress::Sent)));
}

#[test]
fn a_connection_that_changes_without_a_stop_writes_none() {
    let mut duty = LaneDuty::default();
    duty.note_change(LinkState::Up);
    assert_eq!(duty.next(None, SILENT, at(0)), LaneStep::Rest);
}

#[test]
fn the_time_of_a_silent_peer_runs_from_its_last_answer() {
    let mut duty = LaneDuty::default();
    assert_eq!(duty.next(ACTIVE, SILENT, at(2900)), LaneStep::Hold);
    assert_eq!(duty.next(ACTIVE, SILENT, at(2900)), LaneStep::Write);
    duty.note_written();
    let next = duty.next(ACTIVE, SILENT, at(2901));
    assert_eq!(next, LaneStep::AwaitUntil(at(3000)));
    assert_eq!(duty.next(ACTIVE, SILENT, at(3000)), LaneStep::Await);
    assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Lost)));
}

#[test]
fn a_peer_that_is_silent_already_gets_the_stop_once() {
    let mut duty = LaneDuty::default();
    assert_eq!(duty.next(ACTIVE, SILENT, at(5000)), LaneStep::Hold);
    assert_eq!(duty.next(ACTIVE, SILENT, at(5000)), LaneStep::Write);
    duty.note_written();
    for time in 5000..5200 {
        assert_eq!(duty.next(ACTIVE, SILENT, at(time)), LaneStep::Await);
    }
    assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Lost)));
}

#[test]
fn a_connection_that_is_lost_ends_the_wait_and_its_return_begins_again() {
    for heard in [SILENT, CONFIRMED] {
        let mut duty = written();
        let _step = duty.next(ACTIVE, heard, at(10));
        duty.note_change(LinkState::Lost);
        assert_eq!(duty.next(ACTIVE, heard, at(20)), LaneStep::Await);
        assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Lost)));
        duty.note_change(LinkState::Up);
        assert_eq!(duty.next(ACTIVE, heard, at(30)), LaneStep::Hold);
        assert_eq!(duty.next(ACTIVE, heard, at(30)), LaneStep::Write);
        duty.note_written();
        assert_eq!(duty.next(ACTIVE, CONFIRMED, at(31)), LaneStep::Rest);
    }
}

#[test]
fn a_stop_that_was_never_written_is_tried_over_a_lost_connection_too() {
    let mut duty = LaneDuty::default();
    duty.note_change(LinkState::Lost);
    assert_eq!(duty.next(ACTIVE, SILENT, at(0)), LaneStep::Hold);
    assert_eq!(duty.next(ACTIVE, SILENT, at(0)), LaneStep::Write);
    assert_eq!(duty.next(ACTIVE, SILENT, at(1)), LaneStep::Await);
    assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Lost)));
}

#[test]
fn a_change_over_a_lost_connection_writes_the_stop_once_more() {
    let mut duty = written();
    duty.note_change(LinkState::Lost);
    assert_eq!(duty.next(ACTIVE, SILENT, at(10)), LaneStep::Await);
    duty.note_change(LinkState::Lost);
    assert_eq!(duty.next(ACTIVE, SILENT, at(20)), LaneStep::Hold);
    assert_eq!(duty.next(ACTIVE, SILENT, at(20)), LaneStep::Write);
    assert_eq!(duty.next(ACTIVE, SILENT, at(20)), LaneStep::Await);
}

/// The frame that the queue was writing may go out after the stop and undo it.
#[test]
fn a_stop_beside_an_unfinished_frame_counts_only_once_it_was_written_after_the_frame() {
    let unfinished = |confirmation| Heard {
        is_clear: false,
        ..heard(confirmation, 0)
    };
    let mut duty = LaneDuty::default();
    let missing = unfinished(Confirmation::Missing);
    assert_eq!(duty.next(ACTIVE, missing, at(0)), LaneStep::Hold);
    assert_eq!(duty.next(ACTIVE, missing, at(0)), LaneStep::Write);
    duty.note_written();
    let received = unfinished(Confirmation::Received);
    let next = duty.next(ACTIVE, received, at(10));
    assert_eq!(next, LaneStep::AwaitUntil(at(100)));
    assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Sent)));
    assert_eq!(duty.next(ACTIVE, received, at(100)), LaneStep::Write);

    assert_eq!(duty.next(ACTIVE, CONFIRMED, at(110)), LaneStep::Hold);
    assert_eq!(duty.next(ACTIVE, SILENT, at(110)), LaneStep::Write);
    duty.note_written();
    assert_eq!(duty.next(ACTIVE, CONFIRMED, at(120)), LaneStep::Rest);
    assert_eq!(duty.progress(), Some((FIRST, LaneProgress::Confirmed)));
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
