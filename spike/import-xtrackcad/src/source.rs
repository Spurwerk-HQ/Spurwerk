// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Layouts and parameter files as `XTrackCAD` states them.
//!
//! Lengths are inches, the y axis points up, and angles are degrees clockwise from the y axis.

mod body;
mod endpoint;
mod layout;
mod library;
mod note;
mod object;
mod record;
mod segment;
mod shape;
mod vehicle;

pub use body::{Adjustable, Pier};
pub use endpoint::{Elevation, Endpoint};
pub use layout::{Layer, LayerSettings, Layout};
pub use library::{Library, LibraryContent, LibraryItem};
pub use note::{Note, NoteTarget};
pub use object::{Compound, Content, Object, Structure, Title, Track, TrackFlags, TrackShape};
pub use segment::{
    Corner, DrawingSegment, DrawnShape, DrawnText, LineUse, ObjectSegment, Rounding, ShapeForm,
    Stroke, TrackSegment,
};
pub use shape::{CompassArc, Easement, EasementForm, InchPoint, Side};
pub use vehicle::{InventoryRecord, VehicleRecord};
