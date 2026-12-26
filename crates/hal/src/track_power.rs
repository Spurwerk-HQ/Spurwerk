// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The power of the track.

/// Whether the track carries power.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrackPower {
    /// It carries none.
    Off,
    /// Locomotives can drive.
    On,
}
