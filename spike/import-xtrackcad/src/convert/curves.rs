// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::geometry::Segment;
use crate::plan::End;
use crate::source::{Easement, EasementForm, InchPoint, Side};

use super::frame::Frame;
use super::frame::millimetres;

const FULL_TURN_DEG: f64 = 360.0;
/// Below this sweep, a curve without further turns is a full circle rather than nothing.
const SMALLEST_SWEEP_DEG: f64 = 1e-6;

/// The arc from `first` to `second` that leaves `first` against its direction.
pub(super) fn arc(
    centre: InchPoint,
    radius: f64,
    turns: u32,
    first: &End,
    second: &End,
) -> Segment {
    let centre = Frame::LAYOUT.point(centre);
    let angle_to = |end: &End| {
        let y_mm = end.position.y_mm - centre.y_mm;
        y_mm.atan2(end.position.x_mm - centre.x_mm).to_degrees()
    };
    let start_deg = angle_to(first);
    // Into the arc, the direction is that of the end reversed; it lies 90° ahead of the radius on a
    // counter-clockwise arc and 90° behind it on a clockwise one.
    let is_clockwise = (first.direction_deg - start_deg).to_radians().sin() > 0.0;
    let turn = if is_clockwise { -1.0 } else { 1.0 };
    let part = (turn * (angle_to(second) - start_deg)).rem_euclid(FULL_TURN_DEG);
    let part = if turns == 0 && part < SMALLEST_SWEEP_DEG { FULL_TURN_DEG } else { part };
    Segment::Arc {
        centre,
        radius_mm: millimetres(radius.abs()),
        start_deg,
        sweep_deg: turn * (part + f64::from(turns) * FULL_TURN_DEG),
    }
}

/// The easement as a Bézier curve, which represents a cubic parabola exactly.
pub(super) fn easement(easement: &Easement) -> Segment {
    let (start, end) = match easement.form {
        EasementForm::Single => (easement.from, easement.to),
        EasementForm::Flipped => (easement.to, easement.from),
        EasementForm::SCurve => (easement.from, -easement.to),
    };
    let side = match easement.side {
        Side::Left => -1.0,
        Side::Right => 1.0,
    };
    let steepness = side / (6.0 * easement.radius * easement.length);
    let third = (end - start) / 3.0;
    let on_curve = |along: f64| InchPoint { x: steepness * along.powi(3), y: along };
    let control = |along: f64, step: f64| InchPoint {
        x: steepness * along.powi(2) * (along + 3.0 * step),
        y: along + step,
    };
    Frame::new(easement.origin, easement.axis_deg).bezier([
        on_curve(start),
        control(start, third),
        control(end, -third),
        on_curve(end),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Point;

    fn end(x_mm: f64, y_mm: f64, direction_deg: f64) -> End {
        End { position: Point { x_mm, y_mm }, direction_deg, height_mm: None }
    }

    fn sweep(segment: &Segment) -> f64 {
        match *segment {
            Segment::Arc { sweep_deg, .. } => sweep_deg,
            Segment::Line { .. } | Segment::Bezier { .. } => panic!("not an arc"),
        }
    }

    #[test]
    fn an_arc_follows_the_directions_of_its_ends() {
        let right = end(25.4, 0.0, 270.0);
        let top = end(0.0, 25.4, 180.0);
        assert!((sweep(&arc(InchPoint::default(), 1.0, 0, &right, &top)) - 90.0).abs() < 1e-9);
        assert!((sweep(&arc(InchPoint::default(), 1.0, 0, &top, &right)) + 90.0).abs() < 1e-9);
        assert!((sweep(&arc(InchPoint::default(), 1.0, 2, &right, &top)) - 810.0).abs() < 1e-9);
    }

    #[test]
    fn the_long_way_round_is_kept() {
        let right = end(25.4, 0.0, 90.0);
        let top = end(0.0, 25.4, 0.0);
        assert!((sweep(&arc(InchPoint::default(), 1.0, 0, &right, &top)) + 270.0).abs() < 1e-9);
    }

    #[test]
    fn the_middle_of_an_easement_lies_on_the_parabola() {
        let parabola = Easement {
            origin: InchPoint::default(),
            axis_deg: 0.0,
            from: 2.0,
            to: 6.0,
            radius: 10.0,
            length: 8.0,
            side: Side::Right,
            form: EasementForm::Single,
        };
        let Segment::Bezier { start, start_control, end_control, end } = easement(&parabola) else {
            panic!("not a Bézier curve");
        };
        let middle = |a: f64, b: f64, c: f64, d: f64| (a + 3.0 * b + 3.0 * c + d) / 8.0;
        let x_mm = middle(start.x_mm, start_control.x_mm, end_control.x_mm, end.x_mm);
        let y_mm = middle(start.y_mm, start_control.y_mm, end_control.y_mm, end.y_mm);
        assert!((y_mm - 4.0 * 25.4).abs() < 1e-9);
        assert!((x_mm - 64.0 / 480.0 * 25.4).abs() < 1e-9);
    }
}
