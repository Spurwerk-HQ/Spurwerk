// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::finding::{Finding, FindingReason};
use crate::geometry::Segment;
use crate::plan::{
    End, ImportPlan, Track, TrackKind, TrackLook, TrackPath, TrackSource, Turntable,
};
use crate::scales::ScaleTable;
use crate::source::{self, Compound, Elevation, Endpoint, ObjectSegment, TrackShape};
use crate::style::LineType;

use super::JOIN_TOLERANCE_MM;
use super::curves;
use super::drawings;
use super::frame::{self, Frame};
use super::layout_point;
use super::paths;

/// Adds a track object with the drawing that belongs to it.
pub(super) fn add(
    plan: &mut ImportPlan,
    line: usize,
    layer: usize,
    track: &source::Track,
    scales: &ScaleTable,
) {
    let ends: Vec<End> = track.ends.iter().map(end).collect();
    let mut reasons = Vec::new();
    let mut source = TrackSource::Free;
    let mut turntable = None;
    let (kind, paths) = match &track.shape {
        TrackShape::Turntable { centre, radius, current_end } => {
            turntable = Some(Turntable {
                centre: layout_point(*centre),
                radius_mm: frame::millimetres(*radius),
                bridge_end: usize::try_from(*current_end).ok().filter(|&end| end < ends.len()),
            });
            (TrackKind::Turntable, Vec::new())
        }
        TrackShape::Compound(compound) => {
            let (paths, broken) = paths::of_compound(compound, &ends);
            reasons.extend(broken);
            if let Some(article) = super::article(&compound.title) {
                source = TrackSource::Article(article);
            }
            add_drawing(plan, line, layer, compound);
            (kind(&ends, &paths), paths)
        }
        TrackShape::Straight
        | TrackShape::Curve { .. }
        | TrackShape::Easement(_)
        | TrackShape::Beziers(_) => {
            let path = plain_path(&track.shape, &ends);
            if path.is_none() {
                reasons.push(FindingReason::BrokenPath(String::new()));
            }
            (TrackKind::Plain, path.into_iter().collect())
        }
    };
    plan.findings.extend(reasons.into_iter().map(|reason| Finding { line, reason }));
    plan.tracks.push(Track {
        line,
        kind,
        source,
        gauge_mm: scales.get(&track.scale).map(|scale| scale.gauge_mm),
        layer,
        is_hidden: track.flags.is_hidden(),
        look: TrackLook {
            has_sleepers: track.flags.has_sleepers(),
            is_on_bridge: track.flags.is_on_bridge(),
            has_roadbed: track.flags.has_roadbed(),
        },
        turntable,
        ends,
        paths,
    });
}

pub(super) fn end(endpoint: &Endpoint) -> End {
    End {
        position: layout_point(endpoint.position),
        direction_deg: frame::direction(endpoint.direction_deg),
        height_mm: match endpoint.elevation {
            Elevation::Defined(height) => Some(frame::millimetres(height)),
            Elevation::None | Elevation::Derived | Elevation::Station(_) => None,
        },
    }
}

/// The path of a track with two ends, or `None` where its curve misses them.
fn plain_path(shape: &TrackShape, ends: &[End]) -> Option<TrackPath> {
    let [first, second] = ends else {
        return None;
    };
    let segments = match shape {
        TrackShape::Straight => {
            vec![Segment::Line { start: first.position, end: second.position }]
        }
        TrackShape::Curve { centre, radius, turns } => {
            vec![curves::arc(*centre, *radius, *turns, first, second)]
        }
        TrackShape::Easement(easement) => vec![curves::easement(easement)],
        TrackShape::Beziers(chain) => {
            chain.iter().map(|points| Frame::LAYOUT.bezier(*points)).collect()
        }
        TrackShape::Compound(_) | TrackShape::Turntable { .. } => return None,
    };
    let is_connected = segments.first()?.start().distance_mm(first.position) <= JOIN_TOLERANCE_MM
        && segments.last()?.end().distance_mm(second.position) <= JOIN_TOLERANCE_MM;
    is_connected.then_some(TrackPath { from_end: 0, to_end: Some(1), position: None, segments })
}

pub(super) fn kind(ends: &[End], paths: &[TrackPath]) -> TrackKind {
    if paths.iter().any(|path| path.position.is_some()) {
        TrackKind::Turnout
    } else {
        match (ends.len(), paths.len()) {
            (1, 1) => TrackKind::DeadEnd,
            (2, 1) => TrackKind::Plain,
            (3.., 2..) => TrackKind::Crossing,
            _ => TrackKind::Other,
        }
    }
}

/// Adds what an article draws besides its track, such as a platform or the pit of a turntable.
fn add_drawing(plan: &mut ImportPlan, line: usize, layer: usize, compound: &Compound) {
    let frame = Frame::new(compound.origin, compound.rotation_deg);
    let segments = compound.segments.iter().filter_map(|segment| match segment {
        ObjectSegment::Drawing(segment) => Some(segment),
        ObjectSegment::Track(..) => None,
    });
    drawings::add(plan, line, layer, &frame, LineType::Solid, segments);
}
