// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed situations of the fake cameras, for the screenshot tour and the UI Automation dumps.

use crate::feed::Camera;
use crate::variants::TRAIN_CAMERA;

/// A situation the cameras are put in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scenario {
    /// Every camera live; Station east records.
    Live,
    /// Station east stops sending and stalls while it records.
    Stalled,
    /// Station east and the train camera lose their connection.
    Lost,
    /// Station east's reference resolves to no camera.
    Unconfigured,
}

impl Scenario {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "live" => Some(Self::Live),
            "stalled" => Some(Self::Stalled),
            "lost" => Some(Self::Lost),
            "unconfigured" => Some(Self::Unconfigured),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Stalled => "stalled",
            Self::Lost => "lost",
            Self::Unconfigured => "unconfigured",
        }
    }

    /// Sets the fake peers; the client states follow over the next seconds.
    pub fn apply(self, cams: &mut [Camera], now: f64) {
        for c in cams.iter_mut() {
            c.peer.reachable = true;
            c.peer.sending = true;
            c.configured = true;
        }
        let Some(east) = cams.first_mut() else { return };
        east.recording_since = Some(now - 12.0);
        east.recording_gap = 0.0;
        match self {
            Self::Live => {}
            Self::Stalled => east.peer.sending = false,
            Self::Lost => {
                east.peer.reachable = false;
                if let Some(train) = cams.get_mut(TRAIN_CAMERA) {
                    train.peer.reachable = false;
                }
            }
            Self::Unconfigured => {
                east.configured = false;
                east.recording_since = None;
            }
        }
    }
}
