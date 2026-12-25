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

use crate::latest_value::Publisher;
use crate::stop_path::slots::LaneSlot;
use crate::stop_path::slots::Slots;

/// Follows the inputs, the signs of life and the lanes until the path ends.
pub(super) fn run(
    mut latch: Latch,
    slots: &Slots,
    clock: &impl Clock,
    mut publisher: Publisher<LatchState>,
) {
    let mut watchdogs = Watchdogs::default();
    let needs_heartbeat = slots.lanes.iter().any(LaneSlot::needs_heartbeat);
    let mut beats_at = needs_heartbeat.then(|| clock.now());
    while !slots.is_ended() {
        // The release goes first, so that a trigger beside it always wins.
        if let Some(number) = slots.take_release() {
            latch.release(number);
        }
        for (input, at) in slots.take_triggers() {
            latch.trigger(StopCause::Input(input), at);
        }
        let now = clock.now();
        if let Some(silent) = watchdogs.look(now, |thread| slots.heard(thread)) {
            latch.trigger(StopCause::Silence(silent), now);
        }
        for lane in &slots.lanes {
            lane.hand(latch.stop());
        }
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
