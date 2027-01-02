// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The transition between a straight and a curve.

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;

use crate::track_body;
use crate::words::Words;

/// The farthest that the parabola may lead from its beginning, in inches. No layout is as wide.
const FARTHEST: f64 = 100_000.0;

/// A stretch of the cubic parabola `offset = distance³ / (6 · radius · length)`. Lengths are in
/// inches.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Easement {
    /// Where the parabola begins, in millimetres, and its bearing there.
    pub(crate) start: DVec2,
    pub(crate) bearing: f64,
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) radius: f64,
    pub(crate) length: f64,
    pub(crate) is_flipped: bool,
    pub(crate) bends_left: bool,
    pub(crate) is_s_curve: bool,
}

impl Easement {
    /// Reads `x y [height] bearing from to radius length options`.
    pub(crate) fn read(words: &mut Words<'_>, has_heights: bool) -> Option<Self> {
        let start = track_body::point_of(words, has_heights)?;
        let [bearing, from, to, radius, length] = words.numbers()?;
        let options = words.flags()?;
        Some(Self {
            start,
            bearing,
            from,
            to,
            radius,
            length,
            bends_left: options & 0b001 != 0,
            is_flipped: options & 0b010 != 0,
            is_s_curve: options & 0b100 != 0,
        })
    }

    /// The curve, which a Bézier represents exactly; `None` if it is only a point or leads off every
    /// layout.
    pub(crate) fn curve(&self) -> Option<Curve> {
        if self.radius <= 0.0 || self.length <= 0.0 {
            return None;
        }
        let (start, end) = match (self.is_s_curve, self.is_flipped) {
            (true, _) => (self.from, -self.to),
            (false, true) => (self.to, self.from),
            (false, false) => (self.from, self.to),
        };
        let side = if self.bends_left { 1.0 } else { -1.0 };
        let steepness = side / (6.0 * self.radius * self.length);
        let offset = |along: f64| steepness * along.powi(3);
        let is_near = |along: f64| along.abs().max(offset(along).abs()) <= FARTHEST;
        if !is_near(start) || !is_near(end) {
            return None;
        }
        let third = (end - start) / 3.0;
        let on_curve = |along: f64| track_body::point(along, offset(along));
        let control = |along: f64, step: f64| {
            track_body::point(
                along + step,
                steepness * along * along * (along + 3.0 * step),
            )
        };
        let points = [
            on_curve(start),
            control(start, third),
            control(end, -third),
            on_curve(end),
        ];
        let curve = Curve::bezier(Bezier(points)).ok()?;
        let turn = track_body::direction(self.bearing);
        Some(curve.placed(Placement::new(self.start, turn)))
    }
}
