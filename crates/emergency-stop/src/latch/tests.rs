// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::time::Duration;

use super::*;
use crate::stop::StopInput;
use crate::stop::Watched;

const FIRST: ConnectionId = ConnectionId::new(1);
const SECOND: ConnectionId = ConnectionId::new(2);

/// How many actions follow each other in the exhaustive test.
const DEPTH: usize = 6;

#[derive(Clone, Copy, Debug)]
enum Action {
    Trigger(StopCause),
    /// Releases the present stop.
    Release,
    /// Releases the stop before the present one.
    ReleaseOld,
    Follow(ConnectionId, LaneProgress),
    /// A lane tells late about the stop before the present one.
    FollowOld(ConnectionId),
}

const ACTIONS: [Action; 8] = [
    Action::Trigger(StopCause::Input(StopInput::Control)),
    Action::Trigger(StopCause::Silence(Watched::Runtime)),
    Action::Release,
    Action::ReleaseOld,
    Action::Follow(FIRST, LaneProgress::Sent),
    Action::Follow(FIRST, LaneProgress::Confirmed),
    Action::Follow(SECOND, LaneProgress::Lost),
    Action::FollowOld(SECOND),
];

fn latch() -> Latch {
    Latch::new([(FIRST, "One".to_owned()), (SECOND, "Two".to_owned())])
}

fn at(step: usize) -> Timestamp {
    Timestamp::from_start(Duration::from_secs(step.try_into().unwrap()))
}

fn before(number: StopNumber) -> StopNumber {
    let number = number.get().get() - 1;
    StopNumber::new(number.try_into().unwrap())
}

fn run(latch: &mut Latch, action: Action, step: usize) {
    let last = latch.state.stop.or(latch.state.released);
    let present = last.map_or(latch.next, |stop| stop.number);
    let old = (present > StopNumber::FIRST).then(|| before(present));
    match action {
        Action::Trigger(cause) => latch.trigger(cause, at(step)),
        Action::Release => latch.release(present),
        Action::ReleaseOld => {
            if let Some(old) = old {
                latch.release(old);
            }
        }
        Action::Follow(id, progress) => latch.follow(id, present, progress),
        Action::FollowOld(id) => {
            if let Some(old) = old {
                latch.follow(id, old, LaneProgress::Confirmed);
            }
        }
    }
}

/// Checks one action in one state against the rules of the latch.
fn check(before: &Latch, action: Action, step: usize) -> Latch {
    let mut latch = before.clone();
    run(&mut latch, action, step);
    let was = before.state();
    let is = latch.state();
    match (action, was.stop) {
        (Action::Trigger(cause), None) => {
            let begun = is.stop.unwrap();
            assert_eq!((begun.cause, begun.at), (cause, at(step)));
            let is_new = |lane: &LaneState| lane.progress == LaneProgress::Sending;
            assert!(is.lanes.iter().all(is_new));
            assert_eq!(is.released, None);
        }
        (Action::Release, Some(ended)) => {
            assert_eq!((is.stop, is.released), (None, Some(ended)));
            assert_eq!(is.lanes, was.lanes);
        }
        (Action::Follow(id, progress), _) if was.stop.or(was.released).is_some() => {
            assert_eq!((is.stop, is.released), (was.stop, was.released));
            for (lane, old) in is.lanes.iter().zip(&was.lanes) {
                let expected = if lane.id == id {
                    progress
                } else {
                    old.progress
                };
                assert_eq!(lane.progress, expected);
            }
        }
        _ => assert_eq!(is, was, "{action:?} changes nothing"),
    }
    latch
}

#[test]
fn every_order_of_actions_keeps_the_rules() {
    let mut latches = vec![latch()];
    for step in 0..DEPTH {
        let next = latches.iter().flat_map(|latch| {
            let check = move |action| check(latch, action, step);
            ACTIONS.into_iter().map(check)
        });
        latches = next.collect();
    }
    assert_eq!(latches.len(), ACTIONS.len().pow(DEPTH.try_into().unwrap()));
}

#[test]
fn a_stop_counts_as_confirmed_only_once_every_backend_has_confirmed_it() {
    let mut latch = latch();
    let unconfirmed = |latch: &Latch| latch.state().unconfirmed().count();
    assert_eq!(unconfirmed(&latch), 0);
    assert!(!latch.state().is_confirmed());
    latch.trigger(StopCause::Input(StopInput::Control), at(0));
    latch.follow(FIRST, StopNumber::FIRST, LaneProgress::Confirmed);
    latch.follow(SECOND, StopNumber::FIRST, LaneProgress::Lost);
    latch.release(StopNumber::FIRST);
    assert_eq!(unconfirmed(&latch), 1);
    assert!(!latch.state().is_confirmed());
    latch.follow(SECOND, StopNumber::FIRST, LaneProgress::Confirmed);
    assert_eq!(unconfirmed(&latch), 0);
    assert!(latch.state().is_confirmed());
}

#[test]
fn a_stop_that_reaches_nobody_is_not_confirmed() {
    let mut latch = Latch::new([]);
    latch.trigger(StopCause::Input(StopInput::Control), at(0));
    assert!(!latch.state().is_confirmed());
}
