// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::geometry::{Point, Segment};
use crate::source::{CompassArc, InchPoint};

const MM_PER_INCH: f64 = 25.4;
const QUARTER_TURN_DEG: f64 = 90.0;
const FULL_TURN_DEG: f64 = 360.0;

/// Converts a length to millimetres.
pub(super) fn millimetres(inches: f64) -> f64 {
    inches * MM_PER_INCH
}

/// Turns a compass angle into one counter-clockwise from the x axis, from 0 to below 360.
pub(super) fn direction(compass_deg: f64) -> f64 {
    (QUARTER_TURN_DEG - compass_deg).rem_euclid(FULL_TURN_DEG)
}

/// The place of a group of segments on the layout.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    origin: InchPoint,
    rotation_deg: f64,
}

impl Frame {
    /// The frame of coordinates that already are those of the layout.
    pub(super) const LAYOUT: Self =
        Self { origin: InchPoint { x: 0.0, y: 0.0 }, rotation_deg: 0.0 };

    /// A frame at `origin`, turned clockwise.
    pub(super) fn new(origin: InchPoint, rotation_deg: f64) -> Self {
        Self { origin, rotation_deg }
    }

    pub(super) fn point(&self, InchPoint { x, y }: InchPoint) -> Point {
        let (sin, cos) = self.rotation_deg.to_radians().sin_cos();
        Point {
            x_mm: millimetres(self.origin.x + x * cos + y * sin),
            y_mm: millimetres(self.origin.y - x * sin + y * cos),
        }
    }

    /// The direction of a text that is turned clockwise from the x axis, from 0 to below 360.
    pub(super) fn text_direction(&self, clockwise_deg: f64) -> f64 {
        (-clockwise_deg - self.rotation_deg).rem_euclid(FULL_TURN_DEG)
    }

    pub(super) fn line(&self, start: InchPoint, end: InchPoint) -> Segment {
        Segment::Line { start: self.point(start), end: self.point(end) }
    }

    pub(super) fn arc(&self, arc: &CompassArc) -> Segment {
        Segment::Arc {
            centre: self.point(arc.centre),
            radius_mm: millimetres(arc.radius),
            start_deg: direction(arc.start_deg + self.rotation_deg),
            sweep_deg: -arc.swing_deg,
        }
    }

    pub(super) fn bezier(&self, points: [InchPoint; 4]) -> Segment {
        let [start, start_control, end_control, end] = points.map(|point| self.point(point));
        Segment::Bezier { start, start_control, end_control, end }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_clockwise_and_scales_to_millimetres() {
        let frame = Frame::new(InchPoint { x: 1.0, y: 2.0 }, 90.0);
        let point = frame.point(InchPoint { x: 3.0, y: 0.0 });
        assert!(point.distance_mm(Point { x_mm: 25.4, y_mm: -25.4 }) < 1e-9);
    }

    #[test]
    fn an_arc_keeps_its_ends() {
        let arc = CompassArc {
            centre: InchPoint { x: 0.0, y: 0.0 },
            radius: 1.0,
            start_deg: 0.0,
            swing_deg: 90.0,
        };
        let segment = Frame::LAYOUT.arc(&arc);
        assert!(segment.start().distance_mm(Point { x_mm: 0.0, y_mm: 25.4 }) < 1e-9);
        assert!(segment.end().distance_mm(Point { x_mm: 25.4, y_mm: 0.0 }) < 1e-9);
    }
}
