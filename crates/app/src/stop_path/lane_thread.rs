// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread that writes the stop to one backend.

use std::thread;
use std::time::Duration;

use spwk_emergency_stop::api::Heard;
use spwk_emergency_stop::api::LaneDuty;
use spwk_emergency_stop::api::LaneStep;
use spwk_hal::api::StopLane;
use spwk_shared_kernel::api::Clock;

use crate::stop_path::epochs::Epoch;
use crate::stop_path::lane_slot::LaneSlot;
use crate::stop_path::slots::Slots;

/// How often the lane looks whether the frame of the queue is out.
const FRAME_POLL: Duration = Duration::from_micros(200);

/// How long a queue writer may take for one frame. After that the stop goes out all the same, and
/// again once the frame is out.
const FRAME_LIMIT: Duration = Duration::from_millis(20);

/// How often the lane looks for a confirmation.
const CONFIRMATION_POLL: Duration = Duration::from_millis(5);

/// Writes every stop that the latch hands over until the path ends.
pub(super) fn run(mut lane: Box<dyn StopLane>, slot: &LaneSlot, slots: &Slots, clock: &impl Clock) {
    let mut duty = LaneDuty::default();
    let mut epoch = Epoch::default();
    while !slots.is_ended() {
        let now = clock.now();
        // It comes first, so that the report counts only if nothing has happened since.
        let present = slot.epoch();
        if present != epoch {
            epoch = present;
            duty.note_change(epoch.link());
        }
        let heard = Heard {
            confirmation: lane.confirmation(),
            at: lane.heard_at(),
            is_clear: lane.is_clear(),
        };
        let order = slot.order();
        let step = duty.next(order, heard, now);
        match step {
            LaneStep::Hold => {
                lane.hold();
                await_frame(lane.as_ref(), clock);
            }
            LaneStep::Write => {
                if lane.write_stop().is_ok() {
                    duty.note_written();
                }
            }
            LaneStep::Release => {
                // A loss, a return or the next stop since the look at the answer keeps the debt.
                if slot.epoch() == epoch && slot.order() == order {
                    lane.release();
                    duty.note_released();
                }
            }
            LaneStep::AwaitUntil(_) | LaneStep::Await | LaneStep::Rest => {}
        }
        if !duty.is_unwritten() && slot.take_heartbeat() {
            // A command station that misses it stops the layout itself.
            let _is_written = lane.write_heartbeat().is_ok();
        }
        if slot.report(duty.progress(), epoch) {
            slots.latch.wake();
        }
        match step {
            LaneStep::Hold | LaneStep::Write | LaneStep::Release => {}
            LaneStep::AwaitUntil(end) => {
                thread::park_timeout(end.since(now).min(CONFIRMATION_POLL));
            }
            LaneStep::Await => thread::park_timeout(CONFIRMATION_POLL),
            LaneStep::Rest => thread::park(),
        }
    }
}

/// Waits for the frame boundary.
fn await_frame(lane: &dyn StopLane, clock: &impl Clock) {
    let end = clock.now().after(FRAME_LIMIT);
    while !lane.is_clear() && clock.now() < end {
        thread::sleep(FRAME_POLL);
    }
}

#[cfg(test)]
mod tests;
