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
    /// The last stop once the user has released it, until the next one.
    pub released: Option<Stop>,
    /// Every connected backend; the progress means the last stop, also after its release.
    pub lanes: Vec<LaneState>,
}

impl LatchState {
    /// The backends that have not confirmed the last stop. None are before the first stop.
    pub fn unconfirmed(&self) -> impl Iterator<Item = &LaneState> {
        let has_stopped = self.stop.or(self.released).is_some();
        let lanes = self.lanes.iter().filter(move |_| has_stopped);
        lanes.filter(|lane| lane.progress != LaneProgress::Confirmed)
    }

    /// Whether every connected backend has confirmed the last stop, and there is one at all.
    #[must_use]
    pub fn is_confirmed(&self) -> bool {
        let has_stopped = self.stop.or(self.released).is_some();
        has_stopped && !self.lanes.is_empty() && self.unconfirmed().next().is_none()
    }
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
                released: None,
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
        self.state.released = None;
        for lane in &mut self.state.lanes {
            lane.progress = LaneProgress::Sending;
        }
    }

    /// Releases the stop with this number; any other one stays.
    pub fn release(&mut self, number: StopNumber) {
        if let Some(stop) = self.state.stop.take_if(|stop| stop.number == number) {
            self.state.released = Some(stop);
        }
    }

    /// Notes how far the stop with this number has come at `connection`, also after its release. A
    /// stop before the last one is over.
    pub fn follow(&mut self, connection: ConnectionId, number: StopNumber, progress: LaneProgress) {
        let last = self.state.stop.or(self.state.released);
        if last.is_none_or(|stop| stop.number != number) {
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
