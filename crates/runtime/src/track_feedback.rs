// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the detectors of a command station told about the track.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_hal::api::Detection;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Presence;

use crate::snapshot::InputState;

/// Every input that a command station can have, and the locomotives that answer.
#[derive(Debug)]
pub(crate) struct TrackFeedback {
    inputs: BTreeMap<FeedbackInput, Option<Occupancy>>,
    detected: BTreeSet<Detection>,
}

impl TrackFeedback {
    /// Nothing is known about the inputs of `support` at first.
    pub(crate) fn new(support: FeedbackSupport) -> Self {
        Self {
            inputs: support.inputs().map(|input| (input, None)).collect(),
            detected: BTreeSet::new(),
        }
    }

    pub(crate) fn inputs(&self) -> Vec<InputState> {
        let state = |(input, occupancy): (&_, &_)| InputState {
            input: *input,
            occupancy: *occupancy,
        };
        self.inputs.iter().map(state).collect()
    }

    pub(crate) fn detected(&self) -> Vec<Detection> {
        self.detected.iter().copied().collect()
    }

    /// Takes in the state of an input; one that the command station cannot have is left out.
    pub(crate) fn hear_occupancy(&mut self, input: FeedbackInput, occupancy: Occupancy) {
        if let Some(known) = self.inputs.get_mut(&input) {
            *known = Some(occupancy);
        }
    }

    pub(crate) fn hear_railcom(&mut self, detection: Detection, presence: Presence) {
        match presence {
            Presence::Here => self.detected.insert(detection),
            Presence::Gone => self.detected.remove(&detection),
        };
    }

    /// Forgets what was reported; the inputs stay.
    pub(crate) fn forget(&mut self) {
        self.inputs.values_mut().for_each(|known| *known = None);
        self.detected.clear();
    }
}
