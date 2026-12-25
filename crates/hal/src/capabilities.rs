// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a backend can do.

use crate::connection_watchdog::ConnectionWatchdog;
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
