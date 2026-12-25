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
    /// The turn comes first: the latch begins it again for every trigger that it takes, so a turn
    /// that began here always gets a stop that ends it.
    pub(super) fn trigger(&self, turns: &Turns, at: Timestamp) {
        turns.begin_stop();
        self.triggered_at.fill(at);
    }

    pub(super) fn take(&self) -> Option<(StopCause, Timestamp)> {
        let at = self.triggered_at.replace(None)?;
        Some((self.cause, at))
    }
}
