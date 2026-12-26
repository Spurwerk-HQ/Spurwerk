// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The measures by which makers describe track.

use spwk_geometry::api::Shape;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::track_geometry::TrackGeometry;
use crate::value::Value;

/// The measures of a track article by its kind. They serve display and parts lists; the plan is
/// drawn from the geometry (ADR-0054 rule 7).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Measures {
    /// A straight.
    Straight {
        /// The length along the centre line.
        length: Value<Length>,
    },
    /// A curve.
    Curve {
        /// The radius of the centre line.
        radius: Value<Length>,
        /// The turn from end to end.
        angle: Value<Angle>,
    },
    /// A turnout with a straight main track.
    Turnout {
        /// The length of the main track.
        length: Value<Length>,
        /// The way along the main track to the start of the curve.
        lead: Value<Length>,
        /// The radius of the diverging track.
        radius: Value<Length>,
        /// The turn of the diverging track.
        angle: Value<Angle>,
        /// The side to which the track diverges.
        side: Side,
    },
    /// A turnout whose tracks both curve to one side.
    CurvedTurnout {
        /// The radius of the inner track, which curves from the points on.
        inner_radius: Value<Length>,
        /// The turn of the inner track.
        inner_angle: Value<Angle>,
        /// The straight between the points and the curve of the outer track.
        lead: Value<Length>,
        /// The radius of the outer track.
        outer_radius: Value<Length>,
        /// The turn of the outer track.
        outer_angle: Value<Angle>,
        /// The side to which both tracks curve.
        side: Side,
    },
    /// Two straights that cross at their middles.
    Crossing {
        /// The length of the main track.
        length: Value<Length>,
        /// The length of the track that crosses it.
        crossing_length: Value<Length>,
        /// The angle between the tracks.
        angle: Value<Angle>,
        /// The side to which the crossing track runs.
        side: Side,
    },
    /// Two straights of one length that cross at their middles, with curves from one to the other
    /// whose points move together.
    Slip {
        /// Whether the curves lie on one side or on both.
        kind: SlipKind,
        /// The length of each straight.
        length: Value<Length>,
        /// The angle between the straights.
        angle: Value<Angle>,
        /// The radius of the curves.
        radius: Value<Length>,
    },
    /// A bridge that turns about its middle.
    Turntable {
        /// The distance between two exits that face each other.
        diameter: Value<Length>,
        /// The smallest angle between two exits, which go round the whole circle.
        division: Value<Angle>,
    },
    /// A bridge that moves sideways between parallel tracks.
    TransferTable {
        /// The distance between two exits that face each other.
        length: Value<Length>,
        /// The distance between neighbouring tracks.
        spacing: Value<Length>,
        /// How many tracks there are on each side.
        tracks: Value<u16>,
    },
    /// Track that is bent and cut on the layout.
    Flex {
        /// The length as sold.
        length: Value<Length>,
    },
    /// Track that no other kind describes, such as a three-way turnout.
    Other,
}

impl Measures {
    /// The measures that a shape shows by itself: those of a single straight or curve.
    #[must_use]
    pub fn of_shape(shape: &TrackGeometry) -> Self {
        let curves = shape.curves();
        let ([curve], [_, _]) = (curves.as_slice(), shape.endpoints()) else {
            return Self::Other;
        };
        match curve.shape() {
            Shape::Straight => Self::Straight {
                length: Value::plain(curve.length()),
            },
            Shape::Arc { radius, angle, .. } => Self::Curve {
                radius: Value::plain(radius),
                angle: Value::plain(angle),
            },
            Shape::Clothoid { .. } | Shape::Bezier(_) => Self::Other,
        }
    }
}

/// How many curves a slip has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlipKind {
    /// One, on one side of the crossing.
    Single,
    /// Two, one on each side.
    Double,
}
