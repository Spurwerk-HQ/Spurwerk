// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread that holds the latch and does nothing else.

use std::thread;

use spwk_emergency_stop::api::Latch;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::StopNumber;
use spwk_emergency_stop::api::Watchdogs;
use spwk_hal::api::HEARTBEAT_PAUSE;
use spwk_hal::api::Turn;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

use crate::latest_value::Publisher;
use crate::stop_path::lane_slot::LaneSlot;
use crate::stop_path::slots::Slots;

/// Follows the inputs, the alarms, the signs of life and the lanes until the path ends and every lane
/// has done its duty.
pub(super) fn run(
    mut latch: Latch,
    slots: &Slots,
    clock: &impl Clock,
    mut publisher: Publisher<LatchState>,
) {
    let mut watchdogs = Watchdogs::default();
    let needs_heartbeat = slots.lanes.iter().any(LaneSlot::needs_heartbeat);
    let mut beats_at = needs_heartbeat.then(|| clock.now());
    loop {
        // What came in before the end is still followed.
        let is_ending = slots.is_ending();
        let now = clock.now();
        decide(&mut latch, &mut watchdogs, slots, now);
        if beats_at.is_some_and(|at| at <= now) {
            beats_at = Some(now.after(HEARTBEAT_PAUSE));
            for lane in &slots.lanes {
                lane.beat();
            }
        }
        for lane in &slots.lanes {
            if let Some((number, progress)) = lane.reported() {
                latch.follow(lane.id, number, progress);
            }
        }
        if is_ending && slots.lanes.iter().all(LaneSlot::is_settled) {
            return;
        }
        let alarm = watchdogs.looks_at().into_iter().chain(beats_at).min();
        slots.set_alarm(alarm);
        let pause = publisher.offer(latch.state());
        let left = alarm.map(|end| end.since(clock.now()));
        match pause.into_iter().chain(left).min() {
            Some(wait) => thread::park_timeout(wait),
            None => thread::park(),
        }
    }
}

/// Takes what came in at `now`, and tells the lanes and whoever commands whether there is a stop.
fn decide(latch: &mut Latch, watchdogs: &mut Watchdogs, slots: &Slots, now: Timestamp) {
    // The look at the turn comes first: whatever triggers from here on changes it.
    let turn = slots.turns.now();
    let requests = slots.requests();
    take_in(latch, watchdogs, slots, now);
    hand_on(latch.stop(), slots, turn);
    slots.hand_on(requests);
}

/// Takes the release, the triggers and the signs of life.
fn take_in(latch: &mut Latch, watchdogs: &mut Watchdogs, slots: &Slots, now: Timestamp) {
    let before = latch.stop();
    // The release goes first, so that a trigger beside it always wins.
    if let Some(number) = slots.take_release() {
        latch.release(number);
    }
    let mut is_asked_for = false;
    for (cause, at) in slots.take_triggers() {
        is_asked_for |= matches!(cause, StopCause::Input(_));
        latch.trigger(cause, at);
    }
    if let Some(silent) = watchdogs.look(now, |thread| slots.take_life(thread)) {
        latch.trigger(StopCause::Silence(silent), now);
    }
    if is_asked_for && before.is_some() && latch.stop() == before {
        // Whoever asks for a stop that is there already may see something that nobody reported.
        slots.lanes.iter().for_each(LaneSlot::renew);
    }
}

/// Hands `stop`, or the end of the one before, to the turns and then to the lanes. `turn` is the
/// one before the latch looked for triggers.
fn hand_on(stop: Option<StopNumber>, slots: &Slots, turn: Turn) {
    let is_decided = if stop.is_some() {
        if slots.turns.now().is_free() {
            slots.turns.begin_stop();
        }
        true
    } else {
        turn.is_free() || slots.turns.end_stop(turn)
    };
    for lane in &slots.lanes {
        // Someone who triggered since then has woken the latch, and the lanes keep what they have.
        if is_decided {
            lane.hand(stop);
        }
        lane.follow_epoch();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use spwk_emergency_stop::api::LaneProgress;
    use spwk_emergency_stop::api::StopInput;
    use spwk_emergency_stop::api::StopOrder;
    use spwk_hal::api::ConnectionId;
    use spwk_hal::api::ConnectionWatchdog;

    use super::*;
    use crate::stop_path::alarm_slots::AlarmSlots;

    /// Slots with one lane.
    fn slots() -> Slots {
        let (latch, turns) = (Arc::default(), Arc::default());
        let id = ConnectionId::new(1);
        let alarms = AlarmSlots::new(id, Arc::clone(&latch), Arc::clone(&turns));
        let lanes = [(ConnectionWatchdog::None, Arc::new(alarms))];
        Slots::new(latch, turns, lanes)
    }

    fn order(slots: &Slots) -> Option<StopOrder> {
        slots.lanes[0].order()
    }

    #[test]
    fn a_trigger_after_the_look_for_triggers_keeps_the_layout_stopped() {
        let slots = slots();
        let mut latch = Latch::new([]);
        let mut watchdogs = Watchdogs::default();
        let now = Timestamp::default();
        slots.trigger(StopInput::Control, now);
        decide(&mut latch, &mut watchdogs, &slots, now);
        let first = latch.stop().unwrap();

        slots.release(first);
        let turn = slots.turns.now();
        take_in(&mut latch, &mut watchdogs, &slots, now);
        assert_eq!(latch.stop(), None);
        slots.trigger(StopInput::Shortcut, now);
        hand_on(latch.stop(), &slots, turn);
        assert!(!slots.turns.now().is_free());
        assert_eq!(order(&slots), Some(StopOrder::Active(first)));

        decide(&mut latch, &mut watchdogs, &slots, now);
        assert!(!slots.turns.now().is_free());
        assert_eq!(order(&slots), Some(StopOrder::Active(first.next())));
    }

    /// The thread that triggers may be held up before it begins the turn.
    #[test]
    fn a_turn_that_begins_after_its_stop_was_released_ends_too() {
        let slots = slots();
        let mut latch = Latch::new([]);
        let mut watchdogs = Watchdogs::default();
        let mut step = || decide(&mut latch, &mut watchdogs, &slots, Timestamp::default());
        slots.turns.begin_stop();
        step();
        assert!(slots.turns.now().is_free());
    }

    #[test]
    fn whoever_stops_a_stopped_layout_gets_the_stop_written_again() {
        let slots = slots();
        let mut latch = Latch::new([]);
        let mut watchdogs = Watchdogs::default();
        let now = Timestamp::default();
        let mut trigger = |input| {
            slots.trigger(input, now);
            decide(&mut latch, &mut watchdogs, &slots, now);
            latch.stop().unwrap()
        };
        let lane = &slots.lanes[0];
        let before = lane.epoch();
        let first = trigger(StopInput::Control);
        assert_eq!(lane.epoch(), before);
        lane.report(Some((first, LaneProgress::Confirmed)), before);
        assert!(lane.is_stopped());
        assert_eq!(trigger(StopInput::Shortcut), first, "it is the same stop");
        assert!(!lane.is_stopped());
    }

    #[test]
    fn only_the_release_of_the_present_stop_gives_free_operation_back() {
        let slots = Slots::new(Arc::default(), Arc::default(), []);
        let mut latch = Latch::new([]);
        let mut watchdogs = Watchdogs::default();
        let now = Timestamp::default();
        let mut step = || {
            decide(&mut latch, &mut watchdogs, &slots, now);
            (latch.stop(), slots.turns.now().is_free())
        };
        assert_eq!(step(), (None, true));
        slots.trigger(StopInput::Control, now);
        let (first, is_free) = step();
        assert!(!is_free);
        let first = first.unwrap();
        // Someone triggers beside the release.
        slots.release(first);
        slots.trigger(StopInput::Shortcut, now);
        assert_eq!(step(), (Some(first.next()), false));
        slots.release(first);
        assert_eq!(step(), (Some(first.next()), false));
        slots.release(first.next());
        assert_eq!(step(), (None, true));
    }
}
