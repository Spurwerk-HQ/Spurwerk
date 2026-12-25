// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::finding::FindingReason;
use crate::geometry::{Point, Segment};
use crate::plan::{End, TrackPath};
use crate::source::{Compound, ObjectSegment, TrackSegment};

use super::JOIN_TOLERANCE_MM;
use super::frame::Frame;

/// The paths of a compound piece, and what is wrong with those left out.
///
/// A piece without any path in the file has [`FindingReason::NoPath`].
pub(super) fn of_compound(
    compound: &Compound,
    ends: &[End],
) -> (Vec<TrackPath>, Vec<FindingReason>) {
    let frame = Frame::new(compound.origin, compound.rotation_deg);
    let depends_on_position =
        compound.paths.iter().any(|(name, _)| Some(name) != compound.paths.first().map(first));
    let mut paths = Vec::new();
    let mut broken = Vec::new();
    if compound.paths.is_empty() {
        broken.push(FindingReason::NoPath);
    }
    for (name, runs) in &compound.paths {
        for run in runs {
            let position = depends_on_position.then(|| name.clone());
            match track_path(run, compound, &frame, ends) {
                Some((from_end, to_end, segments)) => {
                    paths.push(TrackPath { from_end, to_end, position, segments });
                }
                None => broken.push(FindingReason::BrokenPath(name.clone())),
            }
        }
    }
    (paths, broken)
}

fn first<T, U>((first, _): &(T, U)) -> &T {
    first
}

/// Follows a run from an end of the piece, against its direction where only its last segment meets
/// an end.
fn track_path(
    run: &[usize],
    compound: &Compound,
    frame: &Frame,
    ends: &[End],
) -> Option<(usize, Option<usize>, Vec<Segment>)> {
    let segments: Option<Vec<Segment>> = run
        .iter()
        .map(|number| track_segment(compound.segments.get(number.checked_sub(1)?)?, frame))
        .collect();
    let segments = chained(segments?)?;
    let first = nearest_end(ends, segments.first()?.start());
    let last = nearest_end(ends, segments.last()?.end());
    match (first, last) {
        (Some(from_end), to_end) => {
            (to_end != Some(from_end)).then_some((from_end, to_end, segments))
        }
        (None, Some(from_end)) => {
            Some((from_end, None, segments.iter().rev().map(Segment::reversed).collect()))
        }
        (None, None) => None,
    }
}

fn track_segment(segment: &ObjectSegment, frame: &Frame) -> Option<Segment> {
    match segment {
        ObjectSegment::Track(TrackSegment::Straight(start, end), _) => {
            Some(frame.line(*start, *end))
        }
        ObjectSegment::Track(TrackSegment::Curve(arc), _) => Some(frame.arc(arc)),
        ObjectSegment::Track(TrackSegment::Bezier(points), _) => Some(frame.bezier(*points)),
        ObjectSegment::Drawing(_) => None,
    }
}

/// Turns the segments so that each starts where the one before it ends.
///
/// Returns `None` where two neighbours do not touch.
fn chained(segments: Vec<Segment>) -> Option<Vec<Segment>> {
    let mut segments = segments.into_iter();
    let first = segments.next()?;
    let first = match segments.as_slice().first() {
        Some(second) if distance_to(second, first.start()) < distance_to(second, first.end()) => {
            first.reversed()
        }
        _ => first,
    };
    let mut position = first.end();
    let mut chain = vec![first];
    for segment in segments {
        if distance_to(&segment, position) > JOIN_TOLERANCE_MM {
            return None;
        }
        let is_forward =
            segment.start().distance_mm(position) <= segment.end().distance_mm(position);
        let segment = if is_forward { segment } else { segment.reversed() };
        position = segment.end();
        chain.push(segment);
    }
    Some(chain)
}

/// The distance from a point to the nearer end of a segment.
fn distance_to(segment: &Segment, point: Point) -> f64 {
    segment.start().distance_mm(point).min(segment.end().distance_mm(point))
}

fn nearest_end(ends: &[End], point: Point) -> Option<usize> {
    ends.iter()
        .map(|end| end.position.distance_mm(point))
        .enumerate()
        .filter(|&(_, distance)| distance <= JOIN_TOLERANCE_MM)
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(number, _)| number)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(from: f64, to: f64) -> Segment {
        Segment::Line { start: Point { x_mm: from, y_mm: 0.0 }, end: Point { x_mm: to, y_mm: 0.0 } }
    }

    #[test]
    fn a_chain_turns_segments_that_run_backwards() {
        let expected = vec![line(0.0, 10.0), line(10.0, 20.0), line(20.0, 30.0)];
        for stored in [
            vec![line(0.0, 10.0), line(10.0, 20.0), line(20.0, 30.0)],
            vec![line(10.0, 0.0), line(20.0, 10.0), line(20.0, 30.0)],
        ] {
            assert_eq!(chained(stored), Some(expected.clone()));
        }
    }

    #[test]
    fn a_chain_with_a_hole_is_refused() {
        assert_eq!(chained(vec![line(0.0, 10.0), line(15.0, 20.0)]), None);
    }
}
