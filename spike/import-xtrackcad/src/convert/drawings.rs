// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use crate::geometry::Segment;
use crate::plan::{Drawing, DrawingUse, ImportPlan, Label};
use crate::source::{
    Compound, DrawingSegment, InchPoint, LineUse, ObjectSegment, Structure, TrackSegment,
};

use super::frame::Frame;

/// Adds the segments of a drawing, one drawing per use, and its texts as labels.
pub(super) fn add<'a>(
    plan: &mut ImportPlan,
    line: usize,
    layer: usize,
    frame: &Frame,
    segments: impl IntoIterator<Item = &'a DrawingSegment>,
) {
    let mut by_use: BTreeMap<DrawingUse, Vec<Segment>> = BTreeMap::new();
    for segment in segments {
        if let DrawingSegment::Text(position, text) = segment {
            add_label(plan, layer, frame, *position, text);
            continue;
        }
        by_use.entry(purpose(segment)).or_default().extend(curves(segment, frame));
    }
    plan.drawings.extend(
        by_use
            .into_iter()
            .filter(|(_, segments)| !segments.is_empty())
            .map(|(purpose, segments)| Drawing { line, purpose, article: None, layer, segments }),
    );
}

/// Adds a building or the like as one drawing with its article.
pub(super) fn add_structure(
    plan: &mut ImportPlan,
    line: usize,
    layer: usize,
    Structure { compound }: &Structure,
) {
    let frame = Frame::new(compound.origin, compound.rotation_deg);
    for segment in &compound.segments {
        if let ObjectSegment::Drawing(DrawingSegment::Text(position, text)) = segment {
            add_label(plan, layer, &frame, *position, text);
        }
    }
    let segments = structure_curves(compound);
    let article = super::article(&compound.title);
    plan.drawings.push(Drawing { line, purpose: DrawingUse::Structure, article, layer, segments });
}

/// The curves of an article without track. Track segments in it are drawn like lines.
pub(super) fn structure_curves(compound: &Compound) -> Vec<Segment> {
    let frame = Frame::new(compound.origin, compound.rotation_deg);
    compound
        .segments
        .iter()
        .flat_map(|segment| match segment {
            ObjectSegment::Drawing(segment) => curves(segment, &frame),
            ObjectSegment::Track(TrackSegment::Straight(start, end)) => {
                vec![frame.line(*start, *end)]
            }
            ObjectSegment::Track(TrackSegment::Curve(arc)) => vec![frame.arc(arc)],
            ObjectSegment::Track(TrackSegment::Bezier(points)) => vec![frame.bezier(*points)],
        })
        .collect()
}

fn add_label(plan: &mut ImportPlan, layer: usize, frame: &Frame, position: InchPoint, text: &str) {
    let text = text.trim();
    if !text.is_empty() {
        plan.labels.push(Label { layer, position: frame.point(position), text: text.to_owned() });
    }
}

fn purpose(segment: &DrawingSegment) -> DrawingUse {
    match segment {
        DrawingSegment::Line(LineUse::TableEdge, ..) => DrawingUse::TableEdge,
        DrawingSegment::Line(LineUse::Benchwork, ..) => DrawingUse::Benchwork,
        DrawingSegment::Line(LineUse::Dimension, ..) => DrawingUse::Dimension,
        DrawingSegment::Line(LineUse::Plain, ..)
        | DrawingSegment::Arc(_)
        | DrawingSegment::Bezier(_)
        | DrawingSegment::Polyline { .. }
        | DrawingSegment::Text(..) => DrawingUse::Sketch,
    }
}

/// The curves of a drawing segment; none for a text.
pub(super) fn curves(segment: &DrawingSegment, frame: &Frame) -> Vec<Segment> {
    match segment {
        DrawingSegment::Line(_, start, end) => vec![frame.line(*start, *end)],
        DrawingSegment::Arc(arc) => vec![frame.arc(arc)],
        DrawingSegment::Bezier(points) => vec![frame.bezier(*points)],
        DrawingSegment::Polyline { corners, closed } => {
            let next = corners.iter().skip(1).chain(corners.first().filter(|_| *closed));
            corners.iter().zip(next).map(|(start, end)| frame.line(*start, *end)).collect()
        }
        DrawingSegment::Text(..) => Vec::new(),
    }
}
