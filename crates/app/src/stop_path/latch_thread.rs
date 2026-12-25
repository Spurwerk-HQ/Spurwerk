// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread that holds the latch and does nothing else.

use std::thread;

use spwk_emergency_stop::api::Latch;
use spwk_emergency_stop::api::LatchState;

use crate::latest_value::Publisher;
use crate::stop_path::slots::Slots;

/// Follows the inputs and the lanes until the path ends.
pub(super) fn run(mut latch: Latch, slots: &Slots, mut publisher: Publisher<LatchState>) {
    while !slots.is_ended() {
        // The release goes first, so that a trigger beside it always wins.
        if let Some(number) = slots.take_release() {
            latch.release(number);
        }
        for (input, at) in slots.take_triggers() {
            latch.trigger(input, at);
        }
        for lane in &slots.lanes {
            lane.hand(latch.stop());
        }
        for lane in &slots.lanes {
            if let Some((number, progress)) = lane.reported() {
                latch.follow(lane.id, number, progress);
            }
        }
        match publisher.offer(latch.state()) {
            Some(pause) => thread::park_timeout(pause),
            None => thread::park(),
        }
    }
}
