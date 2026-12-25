// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The channel of one cause of a stop.

use spwk_emergency_stop::api::StopCause;
use spwk_hal::api::Turns;
use spwk_shared_kernel::api::TimeSlot;
use spwk_shared_kernel::api::Timestamp;

/// Holds the first trigger of its cause until the latch takes it.
#[derive(Debug)]
pub(super) struct CauseSlot {
    cause: StopCause,
    triggered_at: TimeSlot,
}

impl CauseSlot {
    pub(super) fn new(cause: StopCause) -> Self {
        Self {
            cause,
            triggered_at: TimeSlot::default(),
        }
    }

    pub(super) fn cause(&self) -> StopCause {
        self.cause
    }

    /// Notes the trigger and makes everything void that was asked for before it.
    ///
    /// The trigger comes first: a latch that knows the turn that begins here finds the trigger too,
    /// unless it has taken it already.
    pub(super) fn trigger(&self, turns: &Turns, at: Timestamp) {
        self.triggered_at.fill(at);
        turns.begin_stop();
    }

    pub(super) fn take(&self) -> Option<(StopCause, Timestamp)> {
        let at = self.triggered_at.replace(None)?;
        Some((self.cause, at))
    }
}
