// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::RecordError;
use crate::text::Fields;

/// A point in inches.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InchPoint {
    /// To the right.
    pub x: f64,
    /// Up.
    pub y: f64,
}

impl InchPoint {
    pub(crate) fn read(fields: &mut Fields) -> Result<Self, RecordError> {
        Ok(Self { x: fields.number("x")?, y: fields.number("y")? })
    }
}

/// An arc of a circle by compass angles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompassArc {
    /// The centre of the circle.
    pub centre: InchPoint,
    /// Never negative.
    pub radius: f64,
    /// The direction from the centre to the start.
    pub start_deg: f64,
    /// Clockwise from the start.
    pub swing_deg: f64,
}

/// The side to which an easement bends, seen along its axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    /// To the left.
    Left,
    /// To the right.
    Right,
}

/// The stretch of the parabola that an easement uses, from its first endpoint to its second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EasementForm {
    /// From `from` to `to`, both on the same side of the origin.
    Single,
    /// From `to` to `from`.
    Flipped,
    /// From `from` through the origin to `to` behind it.
    SCurve,
}

/// A transition curve (`JOINT`): the cubic parabola `offset = distance³ / (6 · radius · length)`
/// over a straight axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Easement {
    /// The point without curvature.
    pub origin: InchPoint,
    /// The direction of the axis.
    pub axis_deg: f64,
    /// The first distance along the axis.
    pub from: f64,
    /// The second distance along the axis.
    pub to: f64,
    /// The radius that the full transition reaches.
    pub radius: f64,
    /// The length of the full transition.
    pub length: f64,
    /// Where the curve bends to.
    pub side: Side,
    /// The stretch in use.
    pub form: EasementForm,
}
