// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How places on the layout become numbers of a file.

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::file::Coordinates;
use crate::file::Segment;

/// How many steps a file has for a millimetre or a degree.
const STEPS: f64 = 10_000.0;
/// The most by which the curves of a file leave a transition curve, which it does not know.
const TOLERANCE: Length = Length::from_millimetres(0.01);

/// The rectangle of the file, from whose upper left corner its places count in millimetres.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    left: f64,
    top: f64,
}

/// The heights at both ends of a way, if the plan knows them.
pub(crate) type Climb = Option<[Length; 2]>;

impl Frame {
    pub(crate) fn around(bounds: Bounds) -> Self {
        Self {
            left: bounds.least().x,
            top: bounds.greatest().y,
        }
    }

    pub(crate) fn place(self, place: DVec2) -> [f64; 2] {
        [rounded(place.x - self.left), rounded(self.top - place.y)]
    }

    pub(crate) fn coordinates(self, place: DVec2, height: Option<Length>) -> Coordinates {
        let [x, y] = self.place(place);
        height.map_or(Coordinates::Flat([x, y]), |height| {
            Coordinates::Raised([x, y, rounded(height.millimetres())])
        })
    }

    /// The segments of a way along `curves` that rises evenly.
    pub(crate) fn segments(
        self,
        curves: &[Curve],
        climb: Climb,
    ) -> Result<Vec<Segment>, GeometryError> {
        let mut segments = Vec::with_capacity(curves.len());
        let whole: Length = curves.iter().map(Curve::length).sum();
        let mut along = Length::ZERO;
        for curve in curves {
            for part in at_most_half_circles(curve)? {
                let ends = [along, along + part.length()];
                let heights =
                    ends.map(|at| climb.map(|[from, to]| from + (to - from) * (at / whole)));
                along = ends[1];
                self.push(&part, heights, &mut segments)?;
            }
        }
        Ok(segments)
    }

    fn push(
        self,
        curve: &Curve,
        [first, last]: [Option<Length>; 2],
        segments: &mut Vec<Segment>,
    ) -> Result<(), GeometryError> {
        let (start, end) = (curve.start(), curve.end());
        let p1 = self.coordinates(start.position, first);
        let p2 = self.coordinates(end.position, last);
        match curve.shape() {
            Shape::Straight => segments.push(Segment::Line { p1, p2 }),
            Shape::Arc {
                radius,
                side,
                angle,
            } => {
                let centre = start.position + start.left() * radius.millimetres() * side.sign();
                segments.push(Segment::Arc {
                    p1,
                    p2,
                    center: self.place(centre),
                    radius: rounded(radius.millimetres()),
                    direction: direction(start),
                    angle: rounded(angle.degrees() * side.sign()),
                });
            }
            Shape::Bezier(_) | Shape::Clothoid { .. } => {
                let parts = curve.beziers(TOLERANCE)?;
                let last_part = parts.len().saturating_sub(1);
                for (index, bezier) in parts.into_iter().enumerate() {
                    let [cp1, cp2, cp3, cp4] = bezier.0;
                    segments.push(Segment::Bezier {
                        cp1: self.coordinates(cp1, first.filter(|_| index == 0)),
                        cp2: self.place(cp2),
                        cp3: self.place(cp3),
                        cp4: self.coordinates(cp4, last.filter(|_| index == last_part)),
                    });
                }
            }
        }
        Ok(())
    }
}

/// The direction of `pose` in degrees from up, counter-clockwise and below a full turn.
pub(crate) fn direction(pose: Pose) -> f64 {
    const FULL_TURN: f64 = 360.0;
    let from_up = (pose.direction - Angle::QUARTER_TURN).degrees();
    // Rounding can make a full turn of an angle just below one.
    rounded(rounded(from_up.rem_euclid(FULL_TURN)) % FULL_TURN)
}

pub(crate) fn rounded(value: f64) -> f64 {
    // Adding zero turns a negative zero into a positive one.
    (value * STEPS).round() / STEPS + 0.0
}

/// The arc in two halves if it turns by more than half a circle, whose ends would not tell which
/// way it goes round; any other curve as it is.
fn at_most_half_circles(curve: &Curve) -> Result<Vec<Curve>, GeometryError> {
    match curve.shape() {
        Shape::Arc { angle, .. } if angle > Angle::QUARTER_TURN * 2.0 => {
            let middle = curve.length() * 0.5;
            Ok(vec![
                curve.part(Length::ZERO, middle)?,
                curve.part(middle, curve.length())?,
            ])
        }
        Shape::Straight | Shape::Arc { .. } | Shape::Clothoid { .. } | Shape::Bezier(_) => {
            Ok(vec![*curve])
        }
    }
}
