// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dashes of hidden track, which are part of the plan and grow with it.

use std::iter;

use glam::DVec2;

/// The share of a dash and the gap after it that the dash takes.
const DASH: f64 = 2.0 / 3.0;
/// The most dashes of one line.
const MOST_DASHES: f64 = 4_096.0;

/// A point of a line and its distance from the beginning along the line.
type Milestone = (f64, DVec2);

/// The dashes along the line through `points`, about `period` millimetres from middle to middle.
///
/// The line begins and ends with half a dash, so that joined lines go on without a seam.
pub(crate) fn track_dashes(points: &[DVec2], period: f64) -> Vec<Vec<DVec2>> {
    let line: Vec<Milestone> = points
        .iter()
        .scan(None, |before: &mut Option<Milestone>, point| {
            let along = before.map_or(0.0, |(along, from)| along + from.distance(*point));
            *before = Some((along, *point));
            *before
        })
        .collect();
    let length = line.last().map_or(0.0, |(along, _)| *along);
    if length <= 0.0 {
        return Vec::new();
    }
    let count = (length / period).round().clamp(1.0, MOST_DASHES);
    let period = length / count;
    let half = period * DASH / 2.0;
    iter::successors(Some(0.0), |number| Some(number + 1.0))
        .take_while(|number| *number <= count)
        .map(|number| {
            let middle = number * period;
            part(&line, (middle - half).max(0.0), (middle + half).min(length))
        })
        .collect()
}

/// The part of `line` between two distances from its beginning.
fn part(line: &[Milestone], from: f64, to: f64) -> Vec<DVec2> {
    let first = line.partition_point(|(along, _)| *along <= from);
    let last = line.partition_point(|(along, _)| *along < to);
    let between = line.get(first..last).unwrap_or_default();
    let between = between.iter().map(|(_, point)| *point);
    let start = point_before(line, first, from).into_iter();
    start
        .chain(between)
        .chain(point_before(line, last, to))
        .collect()
}

/// The point at the distance `along`, which lies before the milestone `next`.
fn point_before(line: &[Milestone], next: usize, along: f64) -> Option<DVec2> {
    let (start, from) = line.get(next.checked_sub(1)?)?;
    let (end, to) = line.get(next)?;
    Some(from.lerp(*to, (along - start) / (end - start)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_begins_and_ends_with_half_a_dash() {
        let points = [DVec2::ZERO, DVec2::new(29.0, 0.0)];
        let dashes = track_dashes(&points, 10.0);
        let ends: Vec<_> = dashes
            .iter()
            .map(|dash| [dash[0].x, dash[dash.len() - 1].x])
            .collect();
        let period = 29.0 / 3.0;
        let expected = [
            [0.0, period / 3.0],
            [period * 2.0 / 3.0, period * 4.0 / 3.0],
            [period * 5.0 / 3.0, period * 7.0 / 3.0],
            [period * 8.0 / 3.0, 29.0],
        ];
        assert_eq!(ends.len(), expected.len());
        for (end, expected) in ends.iter().flatten().zip(expected.iter().flatten()) {
            assert!((end - expected).abs() < 1e-9, "{ends:?}");
        }
    }

    #[test]
    fn a_dash_goes_around_a_corner() {
        let corner = DVec2::new(10.0, 0.0);
        let points = [DVec2::ZERO, corner, DVec2::new(10.0, 10.0)];
        let dashes = track_dashes(&points, 10.0);
        assert_eq!(dashes.len(), 3);
        assert_eq!(dashes[1].len(), 3);
        assert!(dashes[1][1].distance(corner) < 1e-9);
    }

    #[test]
    fn a_point_has_no_dashes() {
        let none: Vec<Vec<DVec2>> = Vec::new();
        assert_eq!(track_dashes(&[], 1.0), none);
        assert_eq!(track_dashes(&[DVec2::ONE, DVec2::ONE], 1.0), none);
    }
}
