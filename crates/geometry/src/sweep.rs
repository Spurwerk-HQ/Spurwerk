// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Straights, arcs and clothoids: curves whose curvature changes evenly along them.

use std::f64::consts::TAU;

use glam::DVec2;
use spwk_shared_kernel::api::Angle;

use crate::error::GeometryError;
use crate::placement::Placement;
use crate::pose::Pose;
use crate::quadrature::integral;
use crate::reach::curve_length;
use crate::reach::curve_point;

/// Far more than a helix needs; it bounds the work for one curve.
const MOST_TURNS: f64 = 32.0;
/// The turn per interval at which the integration keeps the precision of `f64`.
const INTEGRATION_STEP: f64 = 0.5;
/// The turn per sample at which the search for the nearest place finds the right neighbours.
const SEARCH_STEP: f64 = 0.2;
const LEAST_SAMPLES: u32 = 8;
/// Halvings after which an interval has the precision of `f64`.
const BISECTIONS: u32 = 60;

/// A curve given by its start, its length in millimetres and the curvatures at its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sweep {
    start: Pose,
    length: f64,
    start_curvature: f64,
    end_curvature: f64,
}

impl Sweep {
    pub(crate) fn new(
        start: Pose,
        length: f64,
        start_curvature: f64,
        end_curvature: f64,
    ) -> Result<Self, GeometryError> {
        let has_radius = |curvature: f64| curvature == 0.0 || curvature.recip().is_finite();
        let curvatures = [start_curvature, end_curvature];
        let is_finite = start.direction.is_finite()
            && curvatures
                .iter()
                .all(|one| one.is_finite() && has_radius(*one));
        if !is_finite {
            return Err(GeometryError::NotFinite);
        }
        curve_point(start.position)?;
        let sweep = Self {
            start,
            length: curve_length(length)?,
            start_curvature,
            end_curvature,
        };
        if sweep.greatest_turn() > MOST_TURNS * TAU {
            return Err(GeometryError::TooManyTurns);
        }
        Ok(sweep)
    }

    pub(crate) const fn start(&self) -> Pose {
        self.start
    }

    pub(crate) const fn length(&self) -> f64 {
        self.length
    }

    pub(crate) const fn curvatures(&self) -> (f64, f64) {
        (self.start_curvature, self.end_curvature)
    }

    /// Whether the curve is a straight or an arc.
    pub(crate) fn is_even(&self) -> bool {
        self.start_curvature.total_cmp(&self.end_curvature).is_eq()
    }

    pub(crate) fn curvature_at(&self, along: f64) -> f64 {
        self.growth().mul_add(along, self.start_curvature)
    }

    /// The turn from the start to `along`.
    pub(crate) fn turn_at(&self, along: f64) -> f64 {
        along * f64::midpoint(self.start_curvature, self.curvature_at(along))
    }

    pub(crate) fn pose_at(&self, along: f64) -> Pose {
        let turn = self.turn_at(along);
        let way = if self.is_even() {
            chord(along, turn)
        } else {
            integral(0.0, along, self.turn_intervals(), |place| {
                DVec2::from_angle(self.turn_at(place))
            })
        };
        Pose::new(
            self.start.position + self.start.tangent().rotate(way),
            (self.start.direction + Angle::from_radians(turn)).normalised(),
        )
    }

    pub(crate) fn reversed(&self) -> Self {
        Self {
            start: self.pose_at(self.length).reversed(),
            length: self.length,
            start_curvature: -self.end_curvature,
            end_curvature: -self.start_curvature,
        }
    }

    pub(crate) fn placed(&self, placement: Placement) -> Self {
        let sign = if placement.is_mirrored() { -1.0 } else { 1.0 };
        Self {
            start: placement.pose(self.start),
            length: self.length,
            start_curvature: sign * self.start_curvature,
            end_curvature: sign * self.end_curvature,
        }
    }

    pub(crate) fn part(&self, from: f64, to: f64) -> Result<Self, GeometryError> {
        Self::new(
            self.pose_at(from),
            to - from,
            self.curvature_at(from),
            self.curvature_at(to),
        )
    }

    /// The place on the curve nearest to `point`.
    pub(crate) fn nearest(&self, point: DVec2) -> f64 {
        let samples = self.samples();
        let step = self.length / f64::from(samples);
        let place = |sample: u32| step * f64::from(sample.min(samples));
        let distance = |sample: u32| self.distance_squared(place(sample), point);
        // A curve that winds comes near a point more than once, so every dip counts.
        (0..=samples)
            .map(|sample| (sample.saturating_sub(1), sample, sample + 1))
            .filter(|(before, sample, after)| {
                let here = distance(*sample);
                here <= distance(*before) && here <= distance(*after)
            })
            .map(|(before, _, after)| self.dip(place(before), place(after), point))
            .min_by(|left, right| {
                self.distance_squared(*left, point)
                    .total_cmp(&self.distance_squared(*right, point))
            })
            .unwrap_or_default()
    }

    /// The place between two others at which the curve stops coming nearer to `point`.
    fn dip(&self, mut before: f64, mut after: f64, point: DVec2) -> f64 {
        for _ in 0..BISECTIONS {
            let middle = f64::midpoint(before, after);
            let pose = self.pose_at(middle);
            if (pose.position - point).dot(pose.tangent()) < 0.0 {
                before = middle;
            } else {
                after = middle;
            }
        }
        f64::midpoint(before, after)
    }

    /// At how many places [`Self::nearest`] looks at most.
    pub(crate) fn most_places_for_nearest(&self) -> u64 {
        // The direction to a point is square to the curve at most twice per turn, and a dip is one
        // of those places or an end.
        let dips = parts(self.greatest_turn(), TAU).saturating_add(1);
        // Every sample is compared with its neighbours, which takes its distance and theirs.
        let sampled = u64::from(self.samples())
            .saturating_add(1)
            .saturating_mul(4);
        sampled.saturating_add(u64::from(dips).saturating_mul(BISECTIONS.into()))
    }

    /// Of how many intervals the integral up to a place on the curve consists, if it needs one.
    pub(crate) fn intervals(&self) -> Option<u32> {
        (!self.is_even()).then(|| self.turn_intervals())
    }

    fn turn_intervals(&self) -> u32 {
        parts(self.greatest_turn(), INTEGRATION_STEP)
    }

    fn samples(&self) -> u32 {
        parts(self.greatest_turn(), SEARCH_STEP).max(LEAST_SAMPLES)
    }

    fn distance_squared(&self, along: f64, point: DVec2) -> f64 {
        self.pose_at(along).position.distance_squared(point)
    }

    fn growth(&self) -> f64 {
        (self.end_curvature - self.start_curvature) / self.length
    }

    /// A bound of the turn between any two places.
    fn greatest_turn(&self) -> f64 {
        self.length * self.start_curvature.abs().max(self.end_curvature.abs())
    }
}

/// The way along an arc of `length` that starts along the x axis and turns by `turn`.
fn chord(length: f64, turn: f64) -> DVec2 {
    let half = turn / 2.0;
    let shortening = if half == 0.0 { 1.0 } else { half.sin() / half };
    DVec2::from_angle(half) * (length * shortening)
}

/// How many steps of at most `step` make up `turn`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a turn is positive and bounded by `MOST_TURNS`"
)]
fn parts(turn: f64, step: f64) -> u32 {
    ((turn / step).ceil() as u32).max(1)
}
