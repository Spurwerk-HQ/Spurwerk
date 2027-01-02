// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread that wakes the latch in time where a timed wait ends only at a tick of the system.

use std::thread;
use std::time::Duration;

use spwk_shared_kernel::api::Clock;

use crate::stop_path::slots::Slots;

/// Whether waiting with a limit is too coarse on this platform. Windows ends such a wait at a tick,
/// every 15.6 ms, while a sleep uses a high-resolution timer.
pub(super) const IS_NEEDED: bool = cfg!(windows);

/// How long before the alarm the thread changes from the coarse wait to the fine one.
const FINE_WAIT: Duration = Duration::from_millis(20);

/// Wakes the latch at every alarm until the path ends.
pub(super) fn run(slots: &Slots, clock: &impl Clock) {
    let mut last = None;
    while !slots.is_ended() {
        let Some(alarm) = slots.alarm().filter(|alarm| Some(*alarm) != last) else {
            thread::park();
            continue;
        };
        let left = alarm.since(clock.now());
        if left > FINE_WAIT {
            thread::park_timeout(left.saturating_sub(FINE_WAIT));
        } else {
            thread::sleep(left);
            last = Some(alarm);
            slots.latch.wake();
        }
    }
}
