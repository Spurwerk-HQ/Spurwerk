// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What detectors tell about the track.

use crate::locomotive::LocomotiveAddress;

/// An input of a feedback module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeedbackInput {
    /// The module, from 1 on.
    pub module: u8,
    /// The contact of the module, from 1 on.
    pub contact: u8,
}

/// Whether something is on the track of an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Occupancy {
    /// Nothing is there.
    Free,
    /// A vehicle is there.
    Occupied,
}

/// A locomotive whose decoder told its address through RailCom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Detection {
    /// Its address.
    pub address: LocomotiveAddress,
    /// Where it is, if the detector watches over one section only.
    pub input: Option<FeedbackInput>,
}

/// Whether a detected locomotive is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Presence {
    /// Its decoder answers.
    Here,
    /// Its decoder answers no longer.
    Gone,
}
