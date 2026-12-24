// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use crate::geometry::Segment;
use crate::plan::{Drawing, DrawingUse, ImportPlan, Label};
use crate::source::{
    Compound, DrawingSegment, DrawnShape, DrawnText, LineUse, ObjectSegment, ShapeForm, Stroke,
    Structure, TrackSegment,
};
use crate::style::{LineType, LineWidth, Shape, ShapeStyle, TextStyle, Timber, TimberProfile};

use super::corners;
use super::frame::{Frame, millimetres};

/// Adds the segments of a drawing, one drawing per use, and its texts as labels.
pub(super) fn add<'a>(
    plan: &mut ImportPlan,
    line: usize,
    layer: usize,
    frame: &Frame,
    line_type: LineType,
    segments: impl IntoIterator<Item = &'a DrawingSegment>,
) {
    let mut by_use: BTreeMap<DrawingUse, Vec<Shape>> = BTreeMap::new();
    for segment in segments {
        match segment {
            DrawingSegment::Text(text) => add_label(plan, layer, frame, text),
            DrawingSegment::Shape(drawn) => {
                by_use
                    .entry(purpose(&drawn.form))
                    .or_default()
                    .push(shape(drawn, frame, line_type));
            }
        }
    }
    plan.drawings.extend(by_use.into_iter().map(|(purpose, shapes)| Drawing {
        line,
        purpose,
        article: None,
        layer,
        shapes,
    }));
}

/// Adds a building or the like as one drawing with its article.
pub(super) fn add_structure(
    plan: &mut ImportPlan,
    line: usize,
    layer: usize,
    Structure { compound, line_type }: &Structure,
) {
    let frame = Frame::new(compound.origin, compound.rotation_deg);
    for segment in &compound.segments {
        if let ObjectSegment::Drawing(DrawingSegment::Text(text)) = segment {
            add_label(plan, layer, &frame, text);
        }
    }
    let shapes = structure_shapes(compound, *line_type);
    let article = super::article(&compound.title);
    plan.drawings.push(Drawing { line, purpose: DrawingUse::Structure, article, layer, shapes });
}

/// The shapes of an article without track. Track segments in it are drawn like lines.
pub(super) fn structure_shapes(compound: &Compound, line_type: LineType) -> Vec<Shape> {
    let frame = Frame::new(compound.origin, compound.rotation_deg);
    compound
        .segments
        .iter()
        .filter_map(|segment| match segment {
            ObjectSegment::Drawing(DrawingSegment::Shape(drawn)) => {
                Some(shape(drawn, &frame, line_type))
            }
            ObjectSegment::Drawing(DrawingSegment::Text(_)) => None,
            ObjectSegment::Track(segment, stroke) => {
                let curve = match segment {
                    TrackSegment::Straight(start, end) => frame.line(*start, *end),
                    TrackSegment::Curve(arc) => frame.arc(arc),
                    TrackSegment::Bezier(points) => frame.bezier(*points),
                };
                Some(Shape {
                    segments: vec![curve],
                    style: line_style(*stroke, line_type),
                    timber: None,
                })
            }
        })
        .collect()
}

/// The shape of a drawing segment on the layout.
pub(super) fn shape(drawn: &DrawnShape, frame: &Frame, line_type: LineType) -> Shape {
    let timber = match drawn.form {
        ShapeForm::Line(LineUse::Benchwork(code), ..) => code.and_then(timber),
        ShapeForm::Line(..)
        | ShapeForm::Arc(_)
        | ShapeForm::Bezier(_)
        | ShapeForm::Polyline { .. } => None,
    };
    Shape {
        segments: curves(&drawn.form, frame),
        style: ShapeStyle { is_filled: drawn.is_filled, ..line_style(drawn.stroke, line_type) },
        timber,
    }
}

/// The look of a text on the layout.
pub(super) fn text_style(text: &DrawnText, frame: &Frame) -> TextStyle {
    const POINTS_PER_INCH: f64 = 144.0;
    TextStyle {
        colour: text.colour,
        height_mm: millimetres(text.size / POINTS_PER_INCH),
        rotation_deg: frame.text_direction(text.rotation_deg),
        is_framed: text.is_framed,
    }
}

fn add_label(plan: &mut ImportPlan, layer: usize, frame: &Frame, drawn: &DrawnText) {
    let text = drawn.text.trim();
    if !text.is_empty() {
        plan.labels.push(Label {
            layer,
            position: frame.point(drawn.position),
            text: text.to_owned(),
            style: Some(text_style(drawn, frame)),
            attachment: None,
        });
    }
}

fn purpose(form: &ShapeForm) -> DrawingUse {
    match form {
        ShapeForm::Line(LineUse::TableEdge, ..) => DrawingUse::TableEdge,
        ShapeForm::Line(LineUse::Benchwork(_), ..) => DrawingUse::Benchwork,
        ShapeForm::Line(LineUse::Dimension, ..) => DrawingUse::Dimension,
        ShapeForm::Line(LineUse::Plain, ..)
        | ShapeForm::Arc(_)
        | ShapeForm::Bezier(_)
        | ShapeForm::Polyline { .. } => DrawingUse::Sketch,
    }
}

fn line_style(stroke: Stroke, line_type: LineType) -> ShapeStyle {
    let width = if stroke.width > 0.0 {
        LineWidth::Millimetres(millimetres(stroke.width))
    } else if stroke.width < 0.0 {
        LineWidth::Heavy
    } else {
        LineWidth::Hairline
    };
    ShapeStyle { colour: stroke.colour, width, line_type, is_filled: false }
}

/// Decodes a timber code: the profile from bit 24, the width from bit 17, the height from bit 9 and
/// the position in the lowest bits. Returns `None` for a code without a size or profile.
fn timber(code: u32) -> Option<Timber> {
    const PROFILE_SHIFT: u32 = 24;
    const WIDTH_SHIFT: u32 = 17;
    const WIDTH_MASK: u32 = 0x7f;
    const HEIGHT_SHIFT: u32 = 9;
    const HEIGHT_MASK: u32 = 0xff;
    const POSITION_MASK: u32 = 0b111;
    let profile = match code >> PROFILE_SHIFT {
        0 => TimberProfile::Rectangular,
        1 => TimberProfile::LGirder,
        2 => TimberProfile::TGirder,
        _ => return None,
    };
    let part = |shift: u32, mask: u32| u8::try_from(code >> shift & mask).ok();
    let size = |shift: u32, mask: u32| part(shift, mask).filter(|&inches| inches > 0);
    Some(Timber {
        profile,
        width_in: size(WIDTH_SHIFT, WIDTH_MASK)?,
        height_in: size(HEIGHT_SHIFT, HEIGHT_MASK)?,
        position: part(0, POSITION_MASK)?,
    })
}

fn curves(form: &ShapeForm, frame: &Frame) -> Vec<Segment> {
    match form {
        ShapeForm::Line(_, start, end) => vec![frame.line(*start, *end)],
        ShapeForm::Arc(arc) => vec![frame.arc(arc)],
        ShapeForm::Bezier(points) => vec![frame.bezier(*points)],
        ShapeForm::Polyline { corners, closed } => corners::polyline(corners, *closed, frame),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timber_codes_name_profile_size_and_position() {
        let decoded = |code| {
            timber(code)
                .map(|found| (found.profile, found.width_in, found.height_in, found.position))
        };
        assert_eq!(decoded(131_584), Some((TimberProfile::Rectangular, 1, 1, 0)));
        assert_eq!(decoded(265_217), Some((TimberProfile::Rectangular, 2, 6, 1)));
        assert_eq!(decoded(526_337), Some((TimberProfile::Rectangular, 4, 4, 1)));
        assert_eq!(decoded(17_041_408), Some((TimberProfile::LGirder, 2, 4, 0)));
        assert_eq!(decoded(255), None);
        assert_eq!(decoded(u32::MAX), None);
    }
}
