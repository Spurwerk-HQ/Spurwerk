// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cubic Béziers, measured along their length.

use glam::DVec2;
use kurbo::CubicBez;
use kurbo::ParamCurve;
use kurbo::ParamCurveArclen;
use kurbo::ParamCurveDeriv;
use kurbo::ParamCurveNearest;
use kurbo::Point;
use kurbo::Vec2;
use spwk_shared_kernel::api::Angle;

use crate::error::GeometryError;
use crate::placement::Placement;
use crate::pose::Pose;
use crate::reach::LEAST_LENGTH;
use crate::reach::curve_length;
use crate::reach::curve_point;

/// The precision of lengths along a Bézier, in millimetres.
const PRECISION: f64 = LEAST_LENGTH;
/// How far from its ends a Bézier is asked for the direction where a handle has no length.
const BESIDE_END: f64 = 1e-6;

/// A cubic Bézier with its length in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cubic {
    curve: CubicBez,
    length: f64,
}

impl Cubic {
    pub(crate) fn new(points: [DVec2; 4]) -> Result<Self, GeometryError> {
        for point in points {
            curve_point(point)?;
        }
        let [start, first, second, end] = points.map(|point| Point::new(point.x, point.y));
        let curve = CubicBez::new(start, first, second, end);
        let length = curve_length(curve.arclen(PRECISION))?;
        Ok(Self { curve, length })
    }

    pub(crate) const fn length(&self) -> f64 {
        self.length
    }

    pub(crate) fn points(&self) -> [DVec2; 4] {
        [self.curve.p0, self.curve.p1, self.curve.p2, self.curve.p3].map(position)
    }

    pub(crate) fn pose_at(&self, along: f64) -> Pose {
        let place = self.place(along);
        let mut slope = self.curve.deriv().eval(place).to_vec2();
        if slope.hypot2() == 0.0 {
            let inside = place.clamp(BESIDE_END, 1.0 - BESIDE_END);
            slope = self.curve.deriv().eval(inside).to_vec2();
        }
        Pose::new(
            position(self.curve.eval(place)),
            Angle::from_radians(slope.atan2()),
        )
    }

    pub(crate) fn curvature_at(&self, along: f64) -> f64 {
        self.curvature(self.place(along))
    }

    /// The curvature with the greatest magnitude among even steps.
    pub(crate) fn tightest(&self) -> f64 {
        const STEPS: u32 = 64;
        (0..=STEPS)
            .map(|step| self.curvature(f64::from(step) / f64::from(STEPS)))
            .max_by(|left, right| left.abs().total_cmp(&right.abs()))
            .unwrap_or_default()
    }

    pub(crate) fn reversed(&self) -> Self {
        let CubicBez { p0, p1, p2, p3 } = self.curve;
        Self {
            curve: CubicBez::new(p3, p2, p1, p0),
            length: self.length,
        }
    }

    pub(crate) fn placed(&self, placement: Placement) -> Self {
        let [start, first, second, end] = self.points().map(|point| {
            let placed = placement.point(point);
            Point::new(placed.x, placed.y)
        });
        Self {
            curve: CubicBez::new(start, first, second, end),
            length: self.length,
        }
    }

    pub(crate) fn part(&self, from: f64, to: f64) -> Result<Self, GeometryError> {
        if to <= from {
            return Err(GeometryError::NoLength);
        }
        let CubicBez { p0, p1, p2, p3 } = self.curve.subsegment(self.place(from)..self.place(to));
        Self::new([p0, p1, p2, p3].map(position))
    }

    pub(crate) fn nearest(&self, point: DVec2) -> f64 {
        let nearest = self
            .curve
            .nearest(Point::new(point.x, point.y), PRECISION * PRECISION);
        self.curve.subsegment(0.0..nearest.t).arclen(PRECISION)
    }

    /// The points between `parts` equal parts of the parameter, both ends included.
    pub(crate) fn polyline(&self, parts: u32) -> Vec<DVec2> {
        (0..=parts)
            .map(|part| position(self.curve.eval(f64::from(part) / f64::from(parts))))
            .collect()
    }

    /// In how many parts a polyline stays within `tolerance` of the curve, at most `most`.
    pub(crate) fn parts(&self, tolerance: f64, most: u32) -> u32 {
        let CubicBez { p0, p1, p2, p3 } = self.curve;
        let bend = |a: Point, b: Point, c: Point| {
            (a.to_vec2() - 2.0 * b.to_vec2() + c.to_vec2()).hypot() * 6.0
        };
        let greatest = bend(p0, p1, p2).max(bend(p1, p2, p3));
        steps((greatest / (8.0 * tolerance)).sqrt(), most)
    }

    /// The parameter of the Bézier `along` its length.
    fn place(&self, along: f64) -> f64 {
        if along <= 0.0 {
            0.0
        } else if along >= self.length {
            1.0
        } else {
            self.curve.inv_arclen(along, PRECISION)
        }
    }

    fn curvature(&self, place: f64) -> f64 {
        let derivative = self.curve.deriv();
        let slope = derivative.eval(place).to_vec2();
        let bend: Vec2 = derivative.deriv().eval(place).to_vec2();
        let speed = slope.hypot();
        if speed == 0.0 {
            0.0
        } else {
            slope.cross(bend) / speed.powi(3)
        }
    }
}

const fn position(point: Point) -> DVec2 {
    DVec2::new(point.x, point.y)
}

/// `wanted` steps, rounded up to at least one and at most `most`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the number is clamped to a range of `u32` first"
)]
pub(crate) fn steps(wanted: f64, most: u32) -> u32 {
    wanted.ceil().clamp(1.0, f64::from(most)) as u32
}
