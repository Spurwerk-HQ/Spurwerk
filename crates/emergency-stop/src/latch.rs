// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The latch: stopped from the first trigger to the release.

use spwk_hal::api::ConnectionId;
use spwk_shared_kernel::api::Timestamp;

use crate::stop::LaneProgress;
use crate::stop::LaneState;
use crate::stop::Stop;
use crate::stop::StopCause;
use crate::stop::StopNumber;

/// What the latch tells everything outside the emergency-stop path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LatchState {
    /// The stop, or `None` while the layout may drive.
    pub stop: Option<Stop>,
    /// Every connected backend; the progress means the present stop.
    pub lanes: Vec<LaneState>,
}

/// Decides whether the layout is stopped.
#[derive(Clone, Debug)]
pub struct Latch {
    state: LatchState,
    next: StopNumber,
}

impl Latch {
    /// A latch for `backends` that nothing has triggered.
    #[must_use]
    pub fn new(backends: impl IntoIterator<Item = (ConnectionId, String)>) -> Self {
        let lane = |(id, name)| LaneState {
            id,
            name,
            progress: LaneProgress::default(),
        };
        Self {
            state: LatchState {
                stop: None,
                lanes: backends.into_iter().map(lane).collect(),
            },
            next: StopNumber::FIRST,
        }
    }

    /// Stops the layout, unless it is stopped already.
    pub fn trigger(&mut self, cause: StopCause, at: Timestamp) {
        if self.state.stop.is_some() {
            return;
        }
        let number = self.next;
        self.next = number.next();
        self.state.stop = Some(Stop { number, cause, at });
        for lane in &mut self.state.lanes {
            lane.progress = LaneProgress::Sending;
        }
    }

    /// Releases the stop with this number; any other one stays.
    pub fn release(&mut self, number: StopNumber) {
        self.state.stop.take_if(|stop| stop.number == number);
    }

    /// Notes how far the stop with this number has come at `connection`.
    pub fn follow(&mut self, connection: ConnectionId, number: StopNumber, progress: LaneProgress) {
        if self.stop() != Some(number) {
            return;
        }
        let mut lanes = self.state.lanes.iter_mut();
        if let Some(lane) = lanes.find(|lane| lane.id == connection) {
            lane.progress = progress;
        }
    }

    /// The number of the present stop.
    #[must_use]
    pub fn stop(&self) -> Option<StopNumber> {
        self.state.stop.map(|stop| stop.number)
    }

    /// The present state.
    #[must_use]
    pub const fn state(&self) -> &LatchState {
        &self.state
    }
}

#[cfg(test)]
mod tests;
