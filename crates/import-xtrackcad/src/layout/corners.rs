// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lines through several corners, which may be rounded.

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;

/// Up to which distance in millimetres two points are one.
const TOUCHING: f64 = 1e-6;

/// How a corner is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rounding {
    /// As it is.
    Sharp,
    /// As a curve from the middle of one side to the middle of the other.
    Smooth,
    /// As a curve that begins and ends half the shorter side away from the corner.
    Rounded,
}

/// A corner of a line.
#[derive(Clone, Copy, Debug)]
pub(super) struct Corner {
    pub(super) position: DVec2,
    pub(super) rounding: Rounding,
}

/// Whether the last corner of a line joins the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Course {
    Open,
    Closed,
}

/// A corner as it is drawn.
struct Turn {
    entry: DVec2,
    exit: DVec2,
    /// The control points of the curve between; `None` for a sharp corner.
    controls: Option<[DVec2; 2]>,
}

impl Turn {
    const fn sharp(position: DVec2) -> Self {
        Self {
            entry: position,
            exit: position,
            controls: None,
        }
    }

    /// The turn at `corner` on the way from `before` to `after`.
    fn new(corner: Corner, before: DVec2, after: DVec2) -> Self {
        let position = corner.position;
        let sides = [before, after].map(|end| position.distance(end));
        let [to_before, to_after] = sides;
        let shorter = to_before.min(to_after);
        if shorter <= TOUCHING {
            return Self::sharp(position);
        }
        match corner.rounding {
            Rounding::Sharp => Self::sharp(position),
            Rounding::Smooth => Self {
                entry: position.midpoint(before),
                exit: position.midpoint(after),
                controls: Some([position; 2]),
            },
            Rounding::Rounded => {
                let entry = position.lerp(before, shorter / to_before / 2.0);
                let exit = position.lerp(after, shorter / to_after / 2.0);
                Self {
                    entry,
                    exit,
                    controls: Some([entry, exit].map(|end| position.midpoint(end))),
                }
            }
        }
    }
}

/// The curves of a line through `corners`. The ends of an open line are always sharp.
pub(super) fn curves(corners: &[Corner], course: Course) -> Vec<Curve> {
    let (Some(first), Some(last)) = (corners.first(), corners.last()) else {
        return Vec::new();
    };
    let is_closed = course == Course::Closed;
    let before = [is_closed.then_some(last)].into_iter();
    let before = before.chain(corners.iter().map(Some));
    let after = corners.iter().skip(1).map(Some);
    let after = after.chain([is_closed.then_some(first)]);
    let turns = corners.iter().zip(before.zip(after));
    let turns: Vec<_> = turns
        .map(|(corner, neighbours)| match neighbours {
            (Some(before), Some(after)) => Turn::new(*corner, before.position, after.position),
            _ => Turn::sharp(corner.position),
        })
        .collect();
    let next = turns.iter().skip(1).map(Some);
    let next = next.chain([turns.first().filter(|_| is_closed)]);
    let mut curves = Vec::new();
    for (turn, next) in turns.iter().zip(next) {
        if let Some([start, end]) = turn.controls {
            curves.extend(Curve::bezier(Bezier([turn.entry, start, end, turn.exit])).ok());
        }
        if let Some(next) = next
            && turn.exit.distance(next.entry) > TOUCHING
        {
            curves.extend(Curve::between(turn.exit, next.entry).ok());
        }
    }
    curves
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square with a side of 4 and corners of this kind.
    fn square(rounding: Rounding) -> [Corner; 4] {
        [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]].map(|place| Corner {
            position: DVec2::from_array(place),
            rounding,
        })
    }

    fn starts(corners: &[Corner], course: Course) -> Vec<[i32; 2]> {
        let curves = curves(corners, course);
        let starts = curves.iter().map(|curve| curve.start().position.round());
        #[expect(clippy::cast_possible_truncation, reason = "the corners are small")]
        let starts = starts.map(|start| [start.x as i32, start.y as i32]);
        starts.collect()
    }

    #[test]
    fn sharp_corners_are_joined_by_straight_lines() {
        let square = square(Rounding::Sharp);
        let closed = [[0, 0], [4, 0], [4, 4], [0, 4]];
        assert_eq!(starts(&square, Course::Closed), closed);
        assert_eq!(starts(&square, Course::Open), closed[..3]);
    }

    #[test]
    fn smooth_corners_meet_in_the_middle_of_the_sides() {
        let square = square(Rounding::Smooth);
        let closed = [[0, 2], [2, 0], [4, 2], [2, 4]];
        assert_eq!(starts(&square, Course::Closed), closed);
        let open = [[0, 0], [2, 0], [4, 2], [2, 4]];
        assert_eq!(starts(&square, Course::Open), open);
    }

    #[test]
    fn a_rounded_corner_takes_half_of_the_shorter_side() {
        let mut corners = square(Rounding::Rounded);
        corners[0].position.x = -4.0;
        let open = [[-4, 0], [2, 0], [4, 2], [2, 4]];
        assert_eq!(starts(&corners, Course::Open), open);
    }

    #[test]
    fn corners_at_one_place_give_no_line() {
        let corner = square(Rounding::Rounded)[0];
        for corners in [&[corner; 3][..], &[]] {
            assert_eq!(curves(corners, Course::Closed), []);
        }
    }
}
