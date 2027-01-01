// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The curves that track follows.

use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::f64::consts::TAU;

use glam::DVec2;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::bezier::Cubic;
use crate::bezier::steps;
use crate::bounds::Bounds;
use crate::curvature::Curvature;
use crate::curvature::Side;
use crate::error::GeometryError;
use crate::parallel;
use crate::placement::Placement;
use crate::pose::Pose;
use crate::reach::is_place;
use crate::sweep::Sweep;

/// The most straight pieces that stand for one curve.
const MOST_STEPS: u32 = 4096;
/// The precision of the rectangle around a curve, in millimetres.
const BOUNDS_TOLERANCE: f64 = 0.01;

/// What rounding may move a point of a straight or an arc, in millimetres.
const ROUNDING: f64 = 1e-6;

/// The control points of a cubic Bézier: its start, its two handles and its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bezier(pub [DVec2; 4]);

/// What kind of curve a curve is, with the measures that make it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A straight.
    Straight,
    /// A part of a circle.
    Arc {
        /// The radius of the circle.
        radius: Length,
        /// Where the curve turns to.
        side: Side,
        /// How far it turns, without a sign.
        angle: Angle,
    },
    /// A curve whose curvature changes evenly along its length.
    Clothoid {
        /// The curvature at the start.
        start: Curvature,
        /// The curvature at the end.
        end: Curvature,
    },
    /// A cubic Bézier.
    Bezier(Bezier),
}

/// The place on a curve that lies nearest to a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    /// The length of the curve up to the place.
    pub along: Length,
    /// The place and the direction of the curve there.
    pub pose: Pose,
    /// The distance between the point and the place.
    pub distance: Length,
}

/// A smooth curve with a start, an end and a length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve(Kind);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Sweep(Sweep),
    Cubic(Cubic),
}

impl Curve {
    /// A straight of `length` from `start`.
    ///
    /// # Errors
    ///
    /// The error says which value makes no curve.
    pub fn straight(start: Pose, length: Length) -> Result<Self, GeometryError> {
        Self::clothoid(start, length, Curvature::STRAIGHT, Curvature::STRAIGHT)
    }

    /// The straight from one point to another.
    ///
    /// # Errors
    ///
    /// The error says that the points coincide or are not finite.
    pub fn between(start: DVec2, end: DVec2) -> Result<Self, GeometryError> {
        let way = end - start;
        let pose = Pose::new(start, Angle::from_radians(way.to_angle()));
        Self::straight(pose, Length::from_millimetres(way.length()))
    }

    /// An arc of `radius` from `start` that turns by `angle` to `side`.
    ///
    /// # Errors
    ///
    /// The error says which value makes no curve.
    pub fn arc(
        start: Pose,
        radius: Length,
        side: Side,
        angle: Angle,
    ) -> Result<Self, GeometryError> {
        if radius <= Length::ZERO {
            return Err(GeometryError::NoRadius);
        }
        let curvature = Curvature::from_radius(radius, side);
        Self::clothoid(start, radius * angle.radians(), curvature, curvature)
    }

    /// A curve of `length` from `start` whose curvature changes evenly from `from` to `to`.
    ///
    /// # Errors
    ///
    /// The error says which value makes no curve.
    pub fn clothoid(
        start: Pose,
        length: Length,
        from: Curvature,
        to: Curvature,
    ) -> Result<Self, GeometryError> {
        Sweep::new(
            start,
            length.millimetres(),
            from.radians_per_millimetre(),
            to.radians_per_millimetre(),
        )
        .map(|sweep| Self(Kind::Sweep(sweep)))
    }

    /// A cubic Bézier.
    ///
    /// # Errors
    ///
    /// The error says that a point is not finite or the curve has no length.
    pub fn bezier(bezier: Bezier) -> Result<Self, GeometryError> {
        Cubic::new(bezier.0).map(|cubic| Self(Kind::Cubic(cubic)))
    }

    /// The kind and the measures of the curve.
    #[must_use]
    pub fn shape(&self) -> Shape {
        match &self.0 {
            Kind::Cubic(cubic) => Shape::Bezier(Bezier(cubic.points())),
            Kind::Sweep(sweep) => {
                let (start, end) = sweep.curvatures();
                let start = Curvature::per_millimetre(start);
                let arc = start.radius().zip(start.side());
                match (sweep.is_even(), arc) {
                    (false, _) => Shape::Clothoid {
                        start,
                        end: Curvature::per_millimetre(end),
                    },
                    (true, None) => Shape::Straight,
                    (true, Some((radius, side))) => Shape::Arc {
                        radius,
                        side,
                        angle: Angle::from_radians(sweep.turn_at(sweep.length())).abs(),
                    },
                }
            }
        }
    }

    /// The curvature at the start and at the end.
    #[must_use]
    pub fn end_curvatures(&self) -> [Curvature; 2] {
        match &self.0 {
            Kind::Sweep(sweep) => {
                let (start, end) = sweep.curvatures();
                [start, end].map(Curvature::per_millimetre)
            }
            Kind::Cubic(_) => [Length::ZERO, self.length()].map(|along| self.curvature_at(along)),
        }
    }

    /// The length along the curve.
    #[must_use]
    pub const fn length(&self) -> Length {
        Length::from_millimetres(match &self.0 {
            Kind::Sweep(sweep) => sweep.length(),
            Kind::Cubic(cubic) => cubic.length(),
        })
    }

    /// The start, looking along the curve.
    #[must_use]
    pub fn start(&self) -> Pose {
        match &self.0 {
            Kind::Sweep(sweep) => sweep.start(),
            Kind::Cubic(cubic) => cubic.pose_at(0.0),
        }
    }

    /// The end, looking away from the curve.
    #[must_use]
    pub fn end(&self) -> Pose {
        self.pose_at(self.length())
    }

    /// The place `along` the curve; one beyond an end is that end.
    #[must_use]
    pub fn pose_at(&self, along: Length) -> Pose {
        let along = self.clamped(along);
        match &self.0 {
            Kind::Sweep(sweep) => sweep.pose_at(along),
            Kind::Cubic(cubic) => cubic.pose_at(along),
        }
    }

    /// The curvature `along` the curve.
    #[must_use]
    pub fn curvature_at(&self, along: Length) -> Curvature {
        let along = self.clamped(along);
        Curvature::per_millimetre(match &self.0 {
            Kind::Sweep(sweep) => sweep.curvature_at(along),
            Kind::Cubic(cubic) => cubic.curvature_at(along),
        })
    }

    /// The curvature where the curve is tightest.
    #[must_use]
    pub fn tightest(&self) -> Curvature {
        Curvature::per_millimetre(match &self.0 {
            Kind::Sweep(sweep) => {
                let (start, end) = sweep.curvatures();
                if start.abs() > end.abs() { start } else { end }
            }
            Kind::Cubic(cubic) => cubic.tightest(),
        })
    }

    /// The same curve from its end to its start.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self(match &self.0 {
            Kind::Sweep(sweep) => Kind::Sweep(sweep.reversed()),
            Kind::Cubic(cubic) => Kind::Cubic(cubic.reversed()),
        })
    }

    /// Whether the points that make the curve lie within reach, also after it was placed.
    #[must_use]
    pub fn is_within_reach(&self) -> bool {
        match &self.0 {
            Kind::Sweep(sweep) => is_place(sweep.start().position),
            Kind::Cubic(cubic) => cubic.points().into_iter().all(is_place),
        }
    }

    /// The curve where `placement` lays it. It may lie beyond reach.
    #[must_use]
    pub fn placed(&self, placement: Placement) -> Self {
        Self(match &self.0 {
            Kind::Sweep(sweep) => Kind::Sweep(sweep.placed(placement)),
            Kind::Cubic(cubic) => Kind::Cubic(cubic.placed(placement)),
        })
    }

    /// The part of the curve between two places along it.
    ///
    /// # Errors
    ///
    /// The error says that a place lies outside the curve or the part has no length.
    pub fn part(&self, from: Length, to: Length) -> Result<Self, GeometryError> {
        if from < Length::ZERO || to > self.length() {
            return Err(GeometryError::OutsideCurve);
        }
        let (from, to) = (from.millimetres(), to.millimetres());
        Ok(Self(match &self.0 {
            Kind::Sweep(sweep) => Kind::Sweep(sweep.part(from, to)?),
            Kind::Cubic(cubic) => Kind::Cubic(cubic.part(from, to)?),
        }))
    }

    /// The place on the curve nearest to `point`.
    #[must_use]
    pub fn nearest(&self, point: DVec2) -> Nearest {
        let along = Length::from_millimetres(match &self.0 {
            Kind::Sweep(sweep) => sweep.nearest(point),
            Kind::Cubic(cubic) => cubic.nearest(point),
        });
        let pose = self.pose_at(along);
        Nearest {
            along,
            pose,
            distance: Length::from_millimetres(pose.position.distance(point)),
        }
    }

    /// Points on the curve, its ends included, whose polyline stays within `tolerance` of it.
    #[must_use]
    pub fn polyline(&self, tolerance: Length) -> Vec<DVec2> {
        let parts = self.parts(tolerance);
        match &self.0 {
            Kind::Cubic(cubic) => cubic.polyline(parts),
            Kind::Sweep(sweep) => {
                let length = sweep.length();
                (0..=parts)
                    .map(|part| {
                        let share = f64::from(part) / f64::from(parts);
                        sweep.pose_at(length * share).position
                    })
                    .collect()
            }
        }
    }

    /// In how many parts a polyline stays within `tolerance` of the curve.
    fn parts(&self, tolerance: Length) -> u32 {
        let tolerance = tolerance.millimetres();
        match &self.0 {
            Kind::Cubic(cubic) => cubic.parts(tolerance, MOST_STEPS),
            Kind::Sweep(sweep) => {
                let curvature = self.tightest().radians_per_millimetre().abs();
                let wanted = sweep.length() * (curvature / (8.0 * tolerance)).sqrt();
                steps(wanted, MOST_STEPS)
            }
        }
    }

    /// A rectangle that holds the curve: as large as a straight or an arc, and at most a few
    /// hundredths of a millimetre larger than any other curve.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        let (start, end) = (self.start(), self.end());
        let ends = [start.position, end.position];
        match self.shape() {
            Shape::Straight => return exact_bounds(ends),
            Shape::Arc {
                radius,
                side,
                angle,
            } => {
                let turns = turns_to_axes(start.direction, side, angle);
                let extremes = turns.map(|turn| self.pose_at(radius * turn).position);
                return exact_bounds(extremes.chain(ends));
            }
            Shape::Clothoid { .. } | Shape::Bezier(_) => {}
        }
        let tolerance = Length::from_millimetres(BOUNDS_TOLERANCE);
        let start = start.position;
        Bounds::around(self.polyline(tolerance))
            .or_else(|| Bounds::around([start]))
            .map_or_else(Bounds::default, |bounds| bounds.grown(BOUNDS_TOLERANCE))
    }

    /// The curves that run `distance` to the left of this one, or to the right when it is negative.
    ///
    /// The parallel of a straight or an arc is exact; any other is made of Béziers that stay within
    /// `tolerance`.
    ///
    /// # Errors
    ///
    /// The error says that the parallel lies beyond the centre of the curve.
    pub fn parallel(
        &self,
        distance: Length,
        tolerance: Length,
    ) -> Result<Vec<Self>, GeometryError> {
        if let Kind::Sweep(sweep) = &self.0
            && sweep.is_even()
        {
            let (curvature, _) = sweep.curvatures();
            let speed = curvature.mul_add(-distance.millimetres(), 1.0);
            if speed <= 0.0 {
                return Err(GeometryError::BeyondCentre);
            }
            let curvature = curvature / speed;
            let start = sweep.start().shifted(distance);
            let parallel = Sweep::new(start, sweep.length() * speed, curvature, curvature)?;
            return Ok(vec![Self(Kind::Sweep(parallel))]);
        }
        self.fitted(distance, tolerance)
    }

    /// Béziers that stay within `tolerance` of the curve, for programs that know no clothoid.
    ///
    /// # Errors
    ///
    /// The error says that a part of the curve is too short for a Bézier.
    pub fn beziers(&self, tolerance: Length) -> Result<Vec<Bezier>, GeometryError> {
        if let Kind::Cubic(cubic) = &self.0 {
            return Ok(vec![Bezier(cubic.points())]);
        }
        let cubics = parallel::fitted(self, 0.0, tolerance.millimetres())?;
        Ok(cubics.iter().map(|cubic| Bezier(cubic.points())).collect())
    }

    fn fitted(&self, distance: Length, tolerance: Length) -> Result<Vec<Self>, GeometryError> {
        let cubics = parallel::fitted(self, distance.millimetres(), tolerance.millimetres())?;
        Ok(cubics
            .into_iter()
            .map(|cubic| Self(Kind::Cubic(cubic)))
            .collect())
    }

    fn clamped(&self, along: Length) -> f64 {
        along.millimetres().clamp(0.0, self.length().millimetres())
    }
}

fn exact_bounds(points: impl IntoIterator<Item = DVec2>) -> Bounds {
    Bounds::around(points).map_or_else(Bounds::default, |bounds| bounds.grown(ROUNDING))
}

/// How far, in radians and at most `angle`, a curve with the direction `start` turns to `side`
/// until it runs along an axis; the circle has its extreme points there.
fn turns_to_axes(start: Angle, side: Side, angle: Angle) -> impl Iterator<Item = f64> {
    let axes = [0.0, FRAC_PI_2, PI, -FRAC_PI_2];
    let turns = axes.map(|axis| match side {
        Side::Left => axis - start.radians(),
        Side::Right => start.radians() - axis,
    });
    let turns = turns.into_iter().map(|turn| turn.rem_euclid(TAU));
    turns.filter(move |turn| *turn <= angle.radians())
}

#[cfg(test)]
mod tests;
mod work;
