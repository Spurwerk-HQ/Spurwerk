// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::geometry::Segment;
use crate::source::{Corner, InchPoint, Rounding};

use super::frame::Frame;

/// Stretches up to this length in inches lie between two roundings that touch.
const TOUCHING: f64 = 1e-9;

/// A corner as it is drawn: the curve starts at `entry` and ends at `exit`.
struct Turn {
    entry: InchPoint,
    exit: InchPoint,
    /// The control points of the curve; `None` for a sharp corner.
    controls: Option<(InchPoint, InchPoint)>,
}

impl Turn {
    fn sharp(position: InchPoint) -> Self {
        Self { entry: position, exit: position, controls: None }
    }

    /// The turn at `corner` on the way from `before` to `after`.
    ///
    /// A smooth corner runs from the middle of one side to the middle of the other, with both
    /// control points at the corner. A rounded one starts and ends half the shorter side away from
    /// the corner, with its control points half-way to it.
    fn new(corner: &Corner, before: InchPoint, after: InchPoint) -> Self {
        let position = corner.position;
        let (to_before, to_after) = (distance(position, before), distance(position, after));
        let shorter = to_before.min(to_after);
        if shorter <= TOUCHING {
            return Self::sharp(position);
        }
        match corner.rounding {
            Rounding::Sharp => Self::sharp(position),
            Rounding::Smooth => Self {
                entry: between(position, before, 0.5),
                exit: between(position, after, 0.5),
                controls: Some((position, position)),
            },
            Rounding::Rounded => {
                let (entry_part, exit_part) = (shorter / to_before / 2.0, shorter / to_after / 2.0);
                Self {
                    entry: between(position, before, entry_part),
                    exit: between(position, after, exit_part),
                    controls: Some((
                        between(position, before, entry_part / 2.0),
                        between(position, after, exit_part / 2.0),
                    )),
                }
            }
        }
    }
}

/// The curves of a line through several corners. The ends of an open line are always sharp.
pub(super) fn polyline(corners: &[Corner], closed: bool, frame: &Frame) -> Vec<Segment> {
    let Some((first, last)) = corners.first().zip(corners.last()) else {
        return Vec::new();
    };
    let before = std::iter::once(closed.then_some(last)).chain(corners.iter().map(Some));
    let after = corners.iter().skip(1).map(Some).chain([closed.then_some(first)]);
    let turns: Vec<Turn> = corners
        .iter()
        .zip(before.zip(after))
        .map(|(corner, neighbours)| match neighbours {
            (Some(before), Some(after)) => Turn::new(corner, before.position, after.position),
            _ => Turn::sharp(corner.position),
        })
        .collect();
    let next = turns.iter().skip(1).map(Some).chain([turns.first().filter(|_| closed)]);
    let mut curves = Vec::new();
    for (turn, next) in turns.iter().zip(next) {
        if let Some((start, end)) = turn.controls {
            curves.push(frame.bezier([turn.entry, start, end, turn.exit]));
        }
        if let Some(next) = next
            && distance(turn.exit, next.entry) > TOUCHING
        {
            curves.push(frame.line(turn.exit, next.entry));
        }
    }
    curves
}

fn distance(from: InchPoint, to: InchPoint) -> f64 {
    (to.x - from.x).hypot(to.y - from.y)
}

/// The point at `part` of the way.
fn between(from: InchPoint, to: InchPoint, part: f64) -> InchPoint {
    InchPoint { x: from.x + (to.x - from.x) * part, y: from.y + (to.y - from.y) * part }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Point;

    const MM_PER_INCH: f64 = 25.4;

    fn corner(x: f64, y: f64, rounding: Rounding) -> Corner {
        Corner { position: InchPoint { x, y }, rounding }
    }

    /// A right angle at (4, 0) between a side of 4 inches and one of 2.
    fn angle(rounding: Rounding) -> Vec<Segment> {
        let corners = [
            corner(0.0, 0.0, Rounding::Rounded),
            corner(4.0, 0.0, rounding),
            corner(4.0, 2.0, Rounding::Smooth),
        ];
        polyline(&corners, false, &Frame::LAYOUT)
    }

    #[track_caller]
    fn assert_curve(segment: &Segment, expected: [(f64, f64); 4]) {
        let Segment::Bezier { start, start_control, end_control, end } = *segment else {
            panic!("no curve: {segment:?}");
        };
        for (point, (x, y)) in [start, start_control, end_control, end].into_iter().zip(expected) {
            let expected = Point { x_mm: x * MM_PER_INCH, y_mm: y * MM_PER_INCH };
            assert!(point.distance_mm(expected) < 1e-9, "{point:?}, not {expected:?}");
        }
    }

    #[test]
    fn a_smooth_corner_runs_between_the_middles_of_its_sides() {
        let curves = angle(Rounding::Smooth);
        assert_eq!(curves.len(), 3);
        assert_curve(&curves[1], [(2.0, 0.0), (4.0, 0.0), (4.0, 0.0), (4.0, 1.0)]);
    }

    #[test]
    fn a_rounded_corner_keeps_the_same_distance_on_both_sides() {
        let curves = angle(Rounding::Rounded);
        assert_eq!(curves.len(), 3);
        assert_curve(&curves[1], [(3.0, 0.0), (3.5, 0.0), (4.0, 0.5), (4.0, 1.0)]);
    }

    #[test]
    fn a_closed_line_of_smooth_corners_has_no_gap_and_no_straight() {
        let corners =
            [(0.0, 0.0), (3.0, 0.0), (1.0, 2.0)].map(|(x, y)| corner(x, y, Rounding::Smooth));
        let curves = polyline(&corners, true, &Frame::LAYOUT);
        assert_eq!(curves.len(), 3);
        for (curve, next) in curves.iter().zip(curves.iter().cycle().skip(1)) {
            assert!(curve.end().distance_mm(next.start()) < 1e-9);
        }
    }

    #[test]
    fn a_doubled_corner_is_sharp() {
        let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(x, y)| corner(x, y, Rounding::Rounded));
        assert_eq!(polyline(&corners, false, &Frame::LAYOUT).len(), 2);
        assert_eq!(polyline(&corners[..1], true, &Frame::LAYOUT), []);
    }
}
