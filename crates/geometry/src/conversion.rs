// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The same way as another kind of curve (R-TRK-2).

use glam::DVec2;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::curvature::Curvature;
use crate::curvature::Side;
use crate::curve::Curve;
use crate::curve::Shape;
use crate::error::GeometryError;
use crate::root::root;

/// The places at which two curves are compared.
const SAMPLES: u32 = 32;
/// Turns below this one make no arc, in radians.
const LEAST_TURN: f64 = 1e-6;

/// The kinds of curves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShapeKind {
    /// A straight.
    Straight,
    /// A part of a circle.
    Arc,
    /// A curve whose curvature changes evenly along its length.
    Clothoid,
    /// A cubic Bézier.
    Bezier,
}

impl Shape {
    /// The kind without the measures.
    #[must_use]
    pub const fn kind(&self) -> ShapeKind {
        match self {
            Self::Straight => ShapeKind::Straight,
            Self::Arc { .. } => ShapeKind::Arc,
            Self::Clothoid { .. } => ShapeKind::Clothoid,
            Self::Bezier(_) => ShapeKind::Bezier,
        }
    }
}

impl Curve {
    /// Curves of `kind` that lead the same way, one after the other; only Béziers can be several.
    ///
    /// # Errors
    ///
    /// The error says that no curve of this kind stays within `tolerance` of this one.
    pub fn converted(
        &self,
        kind: ShapeKind,
        tolerance: Length,
    ) -> Result<Vec<Self>, GeometryError> {
        if self.shape().kind() == kind {
            return Ok(vec![*self]);
        }
        let curve = match kind {
            ShapeKind::Bezier => {
                let parts = self.beziers(tolerance)?;
                return parts.into_iter().map(Self::bezier).collect();
            }
            ShapeKind::Straight => Self::between(self.start().position, self.end().position)?,
            ShapeKind::Arc => self.as_arc()?,
            ShapeKind::Clothoid => self.as_clothoid()?,
        };
        if curve.leads_like(self, tolerance) {
            Ok(vec![curve])
        } else {
            Err(GeometryError::OtherShape)
        }
    }

    /// How far the curve turns against the clock, whole turns included.
    #[must_use]
    pub fn turn(&self) -> Angle {
        let place = |step: u32| self.length() * (f64::from(step) / f64::from(SAMPLES));
        let directions = (0..=SAMPLES).map(|step| self.pose_at(place(step)).direction);
        let directions: Vec<_> = directions.collect();
        let turns = directions.iter().zip(directions.iter().skip(1));
        let turns = turns.map(|(from, to)| (*to - *from).normalised().radians());
        Angle::from_radians(turns.sum())
    }

    /// The arc from the start to the end that turns as far.
    fn as_arc(&self) -> Result<Self, GeometryError> {
        let turn = self.turn().radians();
        if turn.abs() < LEAST_TURN {
            return Err(GeometryError::OtherShape);
        }
        let chord = self.end().position.distance(self.start().position);
        let half_sine = (turn / 2.0).sin().abs();
        // Nearly a whole circle has no chord to measure it by.
        let radius = if half_sine > LEAST_TURN {
            chord / (2.0 * half_sine)
        } else {
            self.length().millimetres() / turn.abs()
        };
        let side = if turn > 0.0 { Side::Left } else { Side::Right };
        let turn = Angle::from_radians(turn.abs());
        Self::arc(self.start(), Length::from_millimetres(radius), side, turn)
    }

    /// The clothoid from the start to the end that turns as far.
    fn as_clothoid(&self) -> Result<Self, GeometryError> {
        let (start, end, turn) = (self.start(), self.end(), self.turn().radians());
        let length = self.length().millimetres();
        // The measures are the length and the turn that the curvature at the start would make.
        let made = |measures: DVec2| {
            let from = measures.y / measures.x;
            let to = 2.0 * turn / measures.x - from;
            let [from, to] = [from, to].map(Curvature::per_millimetre);
            Self::clothoid(start, Length::from_millimetres(measures.x), from, to)
        };
        let [from, _] = self.end_curvatures();
        let first = DVec2::new(length, from.radians_per_millimetre() * length);
        let found = root(first, |measures| {
            Ok(made(measures)?.end().position - end.position)
        })?;
        made(found.ok_or(GeometryError::OtherShape)?)
    }

    /// Whether the two curves stay within `tolerance` of each other from their starts to their ends.
    #[must_use]
    pub fn leads_like(&self, other: &Self, tolerance: Length) -> bool {
        self.deviation(other) <= tolerance
    }

    /// The largest distance of a place on one of the two curves from the other, compared at places
    /// evenly spread along both.
    #[must_use]
    pub fn deviation(&self, other: &Self) -> Length {
        let from = |one: &Self, other: &Self| {
            let distances = (0..=SAMPLES).map(|step| {
                let share = f64::from(step) / f64::from(SAMPLES);
                let point = one.pose_at(one.length() * share).position;
                other.nearest(point).distance
            });
            distances.max_by(Length::total_cmp).unwrap_or(Length::ZERO)
        };
        let (own, others) = (from(self, other), from(other, self));
        if own > others { own } else { others }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::Bezier;
    use crate::pose::Pose;

    const TOLERANCE: Length = Length::from_millimetres(0.1);

    fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    fn start() -> Pose {
        Pose::new(DVec2::new(10.0, 20.0), Angle::from_degrees(170.0))
    }

    #[test]
    fn the_deviation_is_the_largest_distance_in_both_directions() {
        let chord = Curve::straight(Pose::default(), mm(100.0)).unwrap();
        let end = Angle::from_degrees(180.0);
        let half = Pose::new(DVec2::ZERO, Angle::from_degrees(-90.0));
        let half = Curve::arc(half, mm(50.0), Side::Left, end).unwrap();
        assert!((chord.deviation(&half) - mm(50.0)).abs() < mm(1e-6));
        let longer = Curve::straight(Pose::default(), mm(120.0)).unwrap();
        for (one, other) in [(chord, longer), (longer, chord)] {
            assert!((one.deviation(&other) - mm(20.0)).abs() < mm(1e-6));
        }
    }

    #[test]
    fn an_arc_and_a_clothoid_come_back_from_their_beziers() {
        let turn = Angle::from_degrees(35.0);
        let arc = Curve::arc(start(), mm(500.0), Side::Right, turn).unwrap();
        let [from, to] = [-0.001, 0.0025].map(Curvature::per_millimetre);
        let clothoid = Curve::clothoid(start(), mm(300.0), from, to).unwrap();
        for curve in [arc, clothoid] {
            let parts = curve.converted(ShapeKind::Bezier, TOLERANCE).unwrap();
            let [bezier] = parts.as_slice() else {
                panic!("{parts:?}");
            };
            let back = bezier.converted(curve.shape().kind(), TOLERANCE).unwrap();
            let [back] = back.as_slice() else {
                panic!("{back:?}");
            };
            assert!((back.length() - curve.length()).abs() < mm(0.05));
            assert!(back.end().position.distance(curve.end().position) < 0.05);
        }
    }

    #[test]
    fn what_bends_is_no_straight_and_what_does_not_is_no_arc() {
        let turn = Angle::from_degrees(20.0);
        let arc = Curve::arc(start(), mm(500.0), Side::Left, turn).unwrap();
        let straight = Curve::straight(start(), mm(200.0)).unwrap();
        for (curve, kind) in [(arc, ShapeKind::Straight), (straight, ShapeKind::Arc)] {
            let refused = curve.converted(kind, TOLERANCE);
            assert_eq!(refused, Err(GeometryError::OtherShape), "{kind:?}");
        }
        let points = [0.0, 40.0, 90.0, 120.0].map(|x| DVec2::new(x, x * 0.5));
        let line = Curve::bezier(Bezier(points)).unwrap();
        let straight = line.converted(ShapeKind::Straight, TOLERANCE).unwrap();
        assert_eq!(straight.len(), 1);
        assert_eq!(straight[0].shape(), Shape::Straight);
    }
}
