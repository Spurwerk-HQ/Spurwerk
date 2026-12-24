// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Layouts and parameter files as `XTrackCAD` states them.
//!
//! Lengths are inches, the y axis points up, and angles are degrees clockwise from the y axis.

mod endpoint;
mod layout;
mod library;
mod object;
mod record;
mod segment;
mod shape;

pub use endpoint::{Elevation, Endpoint};
pub use layout::{Layer, Layout};
pub use library::{Library, LibraryContent, LibraryItem, VehicleRecord};
pub use object::{
    Adjustable, Compound, Content, Note, Object, Structure, Title, Track, TrackShape,
};
pub use segment::{DrawingSegment, LineUse, ObjectSegment, TrackSegment};
pub use shape::{CompassArc, Easement, EasementForm, InchPoint, Side};
