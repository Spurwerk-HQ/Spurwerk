// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a backend can do.

/// What a backend offers; the user interface shows nothing else (R-HW-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Capabilities {
    /// What it offers for the power of the track.
    pub track_power: TrackPowerSupport,
}

impl Capabilities {
    /// Sets what the backend offers for the power of the track.
    #[must_use]
    pub const fn with_track_power(mut self, support: TrackPowerSupport) -> Self {
        self.track_power = support;
        self
    }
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
