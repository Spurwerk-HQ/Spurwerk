// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The curves of a way through a part, in millimetres with `y` upwards.

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::is_height;

use crate::file::Segment;
use crate::file::Units;

/// Places further than this from the corner of the layout are no part of a model railway.
const FARTHEST: f64 = 1.0e7;
/// Places nearer than this, in millimetres, are one.
const SAME_PLACE: f64 = 1.0e-6;

/// How the numbers of a file become places on the layout.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sheet {
    scale: f64,
    /// The height of the layout, from which `y` counts downwards.
    top: f64,
}

impl Sheet {
    /// The sheet of a layout of `width` from top to bottom, if that makes sense.
    pub(crate) fn new(units: Units, width: f64) -> Option<Self> {
        let scale = units.millimetres();
        let top = width * scale;
        (top.is_finite() && top.abs() <= FARTHEST).then_some(Self { scale, top })
    }

    /// The most by which places that belong together lie apart: files round to two decimals.
    pub(crate) const fn tolerance(self) -> f64 {
        const ROUNDING: f64 = 0.02;
        const LEAST: f64 = 1.0;
        (self.scale * ROUNDING).max(LEAST)
    }

    pub(crate) fn place(self, [x, y]: [f64; 2]) -> Option<DVec2> {
        let place = DVec2::new(x * self.scale, self.top - y * self.scale);
        let is_near = place.is_finite() && place.abs().max_element() <= FARTHEST;
        is_near.then_some(place)
    }

    pub(crate) fn height(self, z: f64) -> Option<Length> {
        let height = Length::from_millimetres(z * self.scale);
        is_height(height).then_some(height)
    }
}

/// The direction of `degrees` from up, counter-clockwise.
pub(crate) fn direction(degrees: f64) -> Option<Angle> {
    let angle = Angle::from_degrees(degrees) + Angle::QUARTER_TURN;
    degrees.is_finite().then(|| angle.normalised())
}

/// The curves of a way that begins at `start` and ends at `end`; `None` if they do not lead there.
pub(crate) fn curves(
    segments: &[Segment],
    sheet: Sheet,
    [start, end]: [DVec2; 2],
) -> Option<Vec<Curve>> {
    let count = segments.len();
    let mut curves: Vec<Curve> = Vec::with_capacity(count);
    let mut at = start;
    for (index, segment) in segments.iter().enumerate() {
        let target = (index + 1 == count).then_some(end);
        let target = target_from(segment, sheet, at, target)?;
        if at.distance(target) > SAME_PLACE {
            let curve = curve(segment, sheet, at, target)?;
            at = curve.end().position;
            curves.push(curve);
        }
    }
    let leads_there = at.distance(end) <= sheet.tolerance();
    (leads_there && !curves.is_empty()).then_some(curves)
}

/// Where `segment` leads from `start`: to `end`, or to its own end without one. `None` if it lies
/// elsewhere.
fn target_from(segment: &Segment, sheet: Sheet, start: DVec2, end: Option<DVec2>) -> Option<DVec2> {
    let (first, last) = match segment {
        Segment::Line { p1, p2 } | Segment::Gap { p1, p2 } | Segment::Arc { p1, p2, .. } => {
            (*p1, *p2)
        }
        Segment::Bezier { cp1, cp4, .. } => (*cp1, *cp4),
    };
    let own_end = sheet.place(last.flat())?;
    let end = end.unwrap_or(own_end);
    let is_near = |one: DVec2, other| one.distance(other) <= sheet.tolerance();
    (is_near(sheet.place(first.flat())?, start) && is_near(own_end, end)).then_some(end)
}

/// The curve of `segment` from `start` to `end`.
fn curve(segment: &Segment, sheet: Sheet, start: DVec2, end: DVec2) -> Option<Curve> {
    match segment {
        Segment::Line { .. } | Segment::Gap { .. } => Curve::between(start, end).ok(),
        Segment::Arc {
            center,
            direction: heading,
            ..
        } => arc(start, end, sheet.place(*center)?, direction(*heading)?),
        Segment::Bezier { cp2, cp3, .. } => {
            let points = [start, sheet.place(*cp2)?, sheet.place(*cp3)?, end];
            Curve::bezier(Bezier(points)).ok()
        }
    }
}

/// The arc from `start` to `end` about `centre` that leaves in the direction `heading`.
fn arc(start: DVec2, end: DVec2, centre: DVec2, heading: Angle) -> Option<Curve> {
    let (from, to) = (start - centre, end - centre);
    let is_left = from.perp().dot(DVec2::from_angle(heading.radians())) > 0.0;
    let side = if is_left { Side::Left } else { Side::Right };
    let turned = from.angle_to(to) * side.sign();
    let radius = f64::midpoint(from.length(), to.length());
    if turned >= 0.0 {
        let radius = radius.max(start.distance(end) / 2.0);
        return Curve::arc_between(start, end, Length::from_millimetres(radius), side).ok();
    }
    let turn = Angle::from_radians(turned) + Angle::QUARTER_TURN * 4.0;
    let from = Angle::from_radians(from.to_angle());
    Curve::arc_around(centre, Length::from_millimetres(radius), from, side, turn).ok()
}
