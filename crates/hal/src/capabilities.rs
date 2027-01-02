// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a backend can do.

use crate::connection_watchdog::ConnectionWatchdog;
use crate::feedback::FeedbackInput;
use crate::function::FunctionNumber;

/// What a backend offers; the user interface shows nothing else (R-HW-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Capabilities {
    /// What it offers for the power of the track.
    pub track_power: TrackPowerSupport,
    /// What its peer offers as a watchdog over the connection.
    pub connection_watchdog: ConnectionWatchdog,
    /// What it offers for driving locomotives.
    pub driving: DrivingSupport,
    /// What it offers for turnouts and other accessories.
    pub accessories: AccessorySupport,
    /// What it tells about the track.
    pub feedback: FeedbackSupport,
}

impl Capabilities {
    /// Sets what the backend offers for the power of the track.
    #[must_use]
    pub const fn with_track_power(mut self, support: TrackPowerSupport) -> Self {
        self.track_power = support;
        self
    }

    /// Sets what the peer offers as a watchdog over the connection.
    #[must_use]
    pub const fn with_connection_watchdog(mut self, watchdog: ConnectionWatchdog) -> Self {
        self.connection_watchdog = watchdog;
        self
    }

    /// Sets what the backend offers for driving locomotives.
    #[must_use]
    pub const fn with_driving(mut self, support: DrivingSupport) -> Self {
        self.driving = support;
        self
    }

    /// Sets what the backend offers for turnouts and other accessories.
    #[must_use]
    pub const fn with_accessories(mut self, support: AccessorySupport) -> Self {
        self.accessories = support;
        self
    }

    /// Sets what the backend tells about the track.
    #[must_use]
    pub const fn with_feedback(mut self, support: FeedbackSupport) -> Self {
        self.feedback = support;
        self
    }
}

/// What a backend offers for turnouts and other accessories.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccessorySupport {
    /// It switches none.
    #[default]
    None,
    /// It switches accessories by their DCC address, and tells what others do with them.
    ByAddress,
}

/// What a backend tells about the track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FeedbackSupport {
    /// Nothing.
    #[default]
    None,
    /// The state of the inputs of feedback modules, and which locomotives answer through RailCom.
    Modules {
        /// How many modules there can be.
        modules: u8,
        /// How many contacts each has.
        contacts: u8,
    },
}

impl FeedbackSupport {
    /// Every input that there can be, in their order.
    pub fn inputs(self) -> impl Iterator<Item = FeedbackInput> {
        let (modules, contacts) = match self {
            Self::None => (0, 0),
            Self::Modules { modules, contacts } => (modules, contacts),
        };
        (1..=modules).flat_map(move |module| {
            (1..=contacts).map(move |contact| FeedbackInput { module, contact })
        })
    }
}

/// What a backend offers for driving locomotives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrivingSupport {
    /// It drives none.
    #[default]
    None,
    /// It drives locomotives by their DCC address, and tells what others do with them.
    ByAddress {
        /// The last function that it switches; it switches every one before it too.
        last_function: FunctionNumber,
    },
}

/// What a backend offers for the power of the track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TrackPowerSupport {
    /// It neither switches nor reports it.
    #[default]
    None,
    /// It reports it, but something else switches it.
    Reported,
    /// It switches and reports it.
    Switched,
}
