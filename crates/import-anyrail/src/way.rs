// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A way through a part, fitted to the ends of the part.

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

/// How far lines and ends that belong together may lie apart, in millimetres.
pub(crate) const LOOSE: Length = Length::from_millimetres(3.0);
/// How far the tip of a way may lie from its end without a correction, in millimetres.
const EXACT: f64 = 0.01;

/// A way with the numbers of the ends that it leads between; `None` where the track ends.
#[derive(Clone, Debug)]
pub(crate) struct Way {
    pub(crate) ends: [Option<usize>; 2],
    pub(crate) curves: Vec<Curve>,
}

impl Way {
    pub(crate) fn reversed(&self) -> Self {
        let [from, to] = self.ends;
        Self {
            ends: [to, from],
            curves: self.curves.iter().rev().map(Curve::reversed).collect(),
        }
    }

    /// The way so that it ends at `end`; `None` if it does not lead there.
    pub(crate) fn to(&self, end: usize) -> Option<Self> {
        match self.ends.map(|own| own == Some(end)) {
            [_, true] => Some(self.clone()),
            [true, false] => Some(self.reversed()),
            [false, false] => None,
        }
    }

    /// The way through lines that follow each other, each turned so that it goes on where the one
    /// before ends. It may lead from the second end to the first.
    pub(crate) fn along(curves: &[Curve], ends: [Option<usize>; 2], poses: &[Pose]) -> Self {
        let [from, to] = ends;
        let place = |end: Option<usize>| poses.get(end?).map(|end| end.position);
        let there = chained(curves, place(from));
        let back = chained(curves, place(to));
        let detour = |curves: &[Curve], ends: [Option<usize>; 2]| {
            let tips = [
                curves.first().map(|curve| curve.start().position),
                curves.last().map(|curve| curve.end().position),
            ];
            let places = ends.map(place);
            let offsets = tips.iter().zip(places);
            let offsets = offsets.filter_map(|(tip, place)| Some(tip.as_ref()?.distance(place?)));
            offsets.sum::<f64>()
        };
        if detour(&back, [to, from]) < detour(&there, ends) {
            Self {
                ends: [to, from],
                curves: back,
            }
        } else {
            Self {
                ends,
                curves: there,
            }
        }
    }

    /// The curves, which then meet each other and the ends. The measures of some libraries are
    /// rounded so much that they lie up to [`LOOSE`] apart.
    pub(crate) fn fitted(&self, poses: &[Pose]) -> Option<Vec<Curve>> {
        let mut curves: Vec<Curve> = Vec::with_capacity(self.curves.len());
        for curve in &self.curves {
            let before = curves.last().map(|before| before.end().position);
            let gap = before.map_or(DVec2::ZERO, |before| before - curve.start().position);
            if gap.length() > LOOSE.millimetres() {
                return None;
            }
            curves.push(curve.placed(Placement::new(gap, Angle::ZERO)));
        }
        let start = curves.first()?.start().position;
        let end = curves.last()?.end().position;
        let place = |end: Option<usize>, tip: DVec2| match end {
            Some(end) => poses.get(end).map(|end| end.position),
            None => Some(tip),
        };
        let [from, to] = self.ends;
        let places = [place(from, start)?, place(to, end)?];
        let [from, to] = places;
        let offset = start.distance(from).max(end.distance(to));
        if offset > LOOSE.millimetres() {
            return None;
        }
        if offset <= EXACT {
            return Some(curves);
        }
        let stretch = Stretch::new([start, end], places);
        curves.iter().map(|curve| stretch.curve(curve)).collect()
    }
}

fn chained(curves: &[Curve], start: Option<DVec2>) -> Vec<Curve> {
    let mut at = start;
    let turned = curves.iter().map(|curve| {
        let ends = [curve.start().position, curve.end().position];
        let [near, far] = ends.map(|end| at.map_or(0.0, |at| at.distance(end)));
        let curve = if far < near { curve.reversed() } else { *curve };
        at = Some(curve.end().position);
        curve
    });
    turned.collect()
}

/// Moves, turns and scales the plane.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    from: DVec2,
    to: DVec2,
    /// The turn and the scale as a complex number.
    factor: DVec2,
}

impl Stretch {
    /// Brings two points to two others. Points that lie together are only moved.
    fn new([start, end]: [DVec2; 2], [new_start, new_end]: [DVec2; 2]) -> Self {
        let [old, new] = [end - start, new_end - new_start];
        let factor = if old.length() > LOOSE.millimetres() {
            DVec2::new(old.x, -old.y).rotate(new) / old.length_squared()
        } else {
            DVec2::X
        };
        Self {
            from: start,
            to: new_start,
            factor,
        }
    }

    fn point(&self, point: DVec2) -> DVec2 {
        self.to + self.factor.rotate(point - self.from)
    }

    fn curve(&self, curve: &Curve) -> Option<Curve> {
        let made = match curve.shape() {
            Shape::Straight => {
                let [start, end] = [curve.start(), curve.end()].map(|end| self.point(end.position));
                Curve::between(start, end)
            }
            Shape::Arc {
                radius,
                side,
                angle,
            } => {
                let start = curve.start();
                let turn = Angle::from_radians(self.factor.to_angle());
                let start = Pose::new(self.point(start.position), start.direction + turn);
                Curve::arc(start, radius * self.factor.length(), side, angle)
            }
            Shape::Bezier(Bezier(points)) => {
                Curve::bezier(Bezier(points.map(|point| self.point(point))))
            }
            // The files have no such line.
            Shape::Clothoid { .. } => return None,
        };
        made.ok()
    }
}
