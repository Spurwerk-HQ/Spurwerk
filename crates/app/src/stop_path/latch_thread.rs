// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread that holds the latch and does nothing else.

use std::thread;

use spwk_emergency_stop::api::Latch;
use spwk_emergency_stop::api::LatchState;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::Watchdogs;
use spwk_hal::api::HEARTBEAT_PAUSE;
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
    let before = latch.stop();
    // The release goes first, so that a trigger beside it always wins.
    if let Some(number) = slots.take_release() {
        latch.release(number);
    }
    for (cause, at) in slots.take_triggers() {
        latch.trigger(cause, at);
    }
    if let Some(silent) = watchdogs.look(now, |thread| slots.take_life(thread)) {
        latch.trigger(StopCause::Silence(silent), now);
    }
    if latch.stop().is_some() {
        slots.turns.begin_stop();
    }
    for lane in &slots.lanes {
        lane.hand(latch.stop());
        lane.follow_link();
    }
    if before.is_some() && latch.stop().is_none() {
        slots.turns.end_stop();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use spwk_emergency_stop::api::StopInput;

    use super::*;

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
