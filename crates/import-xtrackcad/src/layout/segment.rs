// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines, areas and texts of a drawing.

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Colour;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingLook;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::Frame;
use spwk_track::api::Label;
use spwk_track::api::LineType;
use spwk_track::api::LineWidth;
use spwk_track::api::NewDrawing;

use super::corners;
use super::corners::Corner;
use super::corners::Course;
use super::corners::Rounding;
use super::layer_line;
use crate::track_body;
use crate::track_body::Arc;
use crate::words::Words;

/// The first version of a segment with a height after each point.
const FIRST_WITH_HEIGHTS: u32 = 3;
/// How many points of the font size are an inch on the layout.
const POINTS_PER_INCH: f64 = 144.0;
/// The type of a polygon whose ends are not joined.
const OPEN: i64 = 2;

/// What a segment draws, and what of it is left out.
#[derive(Debug, Default)]
pub(super) struct Segment {
    /// `None` if nothing can be seen of it.
    pub(super) drawing: Option<NewDrawing>,
    pub(super) left_out: Option<LeftOut>,
}

impl Segment {
    /// A segment of which `shape` can be seen, if it is there and makes sense.
    fn new(shape: Option<DrawingShape>, look: DrawingLook) -> Self {
        let shape = shape.filter(DrawingShape::is_valid);
        Self {
            left_out: shape.is_none().then_some(LeftOut::Drawings),
            drawing: shape.map(|shape| NewDrawing { shape, look }),
        }
    }

    fn without(self, what: LeftOut) -> Self {
        Self {
            left_out: self.left_out.or(Some(what)),
            ..self
        }
    }
}

/// Whether the line is a corner of the polygon in a line before.
pub(super) fn is_corner(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with(|letter: char| letter.is_ascii_digit() || "-.".contains(letter))
}

/// Reads the segment in `line`, of which `following` begins with the corners if it is a polygon;
/// `None` if it cannot be read.
pub(super) fn read(line: &str, following: &[&str], pattern: LineType) -> Option<Segment> {
    let mut words = Words::new(line);
    let words = &mut words;
    let kind = words.word()?;
    let letter = kind.trim_end_matches(|digit: char| digit.is_ascii_digit());
    let version: u32 = kind.strip_prefix(letter)?.parse().unwrap_or_default();
    let has_heights = version >= FIRST_WITH_HEIGHTS;
    if letter == "Z" {
        let colour = layer_line::colour(words.index()?);
        return text(words, colour);
    }
    let look = look(words, pattern)?;
    Some(match letter {
        "L" => {
            let line = DrawingShape::Line(ends(words, has_heights)?);
            Segment::new(Some(line), look)
        }
        "Q" | "B" => meaningful_line(words, look, has_heights)?,
        "M" => {
            let ends = ends(words, has_heights)?;
            Segment::new(Some(dimension(ends)), look)
        }
        "A" => Segment::new(arc(Arc::read(words, has_heights)?), look),
        "G" => {
            let radius = Length::from_inches(words.number()?.abs());
            let centre = track_body::point_of(words, false)?;
            let look = DrawingLook {
                is_filled: true,
                ..look
            };
            Segment::new(Some(circle(centre, radius)), look)
        }
        "H" => bezier(words, look)?,
        "F" | "Y" => {
            let is_filled = letter == "F";
            let count = usize::try_from(words.index()?).ok()?;
            let is_open = !is_filled && words.flags() == Some(OPEN);
            let corners = following.get(..count)?.iter().map(|line| corner(line));
            let corners = corners.collect::<Option<Vec<_>>>()?;
            let course = if is_open {
                Course::Open
            } else {
                Course::Closed
            };
            let path = path(corners::curves(&corners, course));
            Segment::new(path, DrawingLook { is_filled, ..look })
        }
        // Track that belongs to no piece.
        "S" | "C" | "W" => Segment::new(None, look),
        _ => return None,
    })
}

/// Reads `colour width`.
pub(super) fn look(words: &mut Words<'_>, line: LineType) -> Option<DrawingLook> {
    let colour = layer_line::colour(words.index()?);
    let width = words.number()?;
    Some(DrawingLook {
        colour: Some(colour),
        width: if width > 0.0 {
            LineWidth::Real(Length::from_inches(width))
        } else if width < 0.0 {
            LineWidth::Heavy
        } else {
            LineWidth::Usual
        },
        line,
        is_filled: false,
    })
}

/// Reads the ends of a line that stands for something, of which only the line is kept.
pub(super) fn meaningful_line(
    words: &mut Words<'_>,
    look: DrawingLook,
    has_heights: bool,
) -> Option<Segment> {
    let line = DrawingShape::Line(ends(words, has_heights)?);
    Some(Segment::new(Some(line), look).without(LeftOut::LineMeaning))
}

/// Reads the four points of a curve.
pub(super) fn bezier(words: &mut Words<'_>, look: DrawingLook) -> Option<Segment> {
    let mut points = *words;
    points.numbers::<8>()?;
    let curve = track_body::bezier(words);
    Some(Segment::new(
        curve.and_then(|curve| path(vec![curve])),
        look,
    ))
}

/// Reads `x y rotation frame size "text"`.
fn text(words: &mut Words<'_>, colour: Colour) -> Option<Segment> {
    let start = text_start(words)?;
    let has_frame = words.flags()? != 0;
    let size = words.number()?;
    let segment = label(start, words.escaped_text()?, size, colour);
    Some(if has_frame {
        segment.without(LeftOut::TextFrames)
    } else {
        segment
    })
}

/// Reads `x y rotation "text" size`.
pub(super) fn single_text(words: &mut Words<'_>, colour: Colour) -> Option<Segment> {
    let start = text_start(words)?;
    let text = words.escaped_text()?;
    Some(label(start, text, words.number()?, colour))
}

fn text_start(words: &mut Words<'_>) -> Option<Pose> {
    let position = track_body::point_of(words, false)?;
    let clockwise = words.number()?;
    Some(Pose::new(position, Angle::from_degrees(-clockwise)))
}

fn label(start: Pose, text: String, size: f64, colour: Colour) -> Segment {
    let label = Label {
        start,
        text_size: Length::from_inches(size / POINTS_PER_INCH),
        text,
    };
    let look = DrawingLook {
        colour: Some(colour),
        ..DrawingLook::default()
    };
    Segment::new(Some(DrawingShape::Text(label)), look)
}

/// Reads `x y [height] x y`.
fn ends(words: &mut Words<'_>, has_heights: bool) -> Option<[DVec2; 2]> {
    let from = track_body::point_of(words, has_heights)?;
    Some([from, track_body::point_of(words, false)?])
}

const fn dimension(ends: [DVec2; 2]) -> DrawingShape {
    DrawingShape::Dimension(Dimension {
        ends,
        anchors: [None; 2],
        offset: Length::ZERO,
        text_size: Dimension::USUAL_TEXT_SIZE,
    })
}

fn arc(arc: Arc) -> Option<DrawingShape> {
    if arc.turn >= Angle::FULL_TURN {
        return Some(circle(arc.centre, arc.radius));
    }
    path(vec![arc.curve()?])
}

fn circle(centre: DVec2, radius: Length) -> DrawingShape {
    DrawingShape::Ellipse(Frame {
        centre: Pose::new(centre, Angle::ZERO),
        width: radius * 2.0,
        height: radius * 2.0,
    })
}

fn path(curves: Vec<Curve>) -> Option<DrawingShape> {
    DrawingPath::new(curves).map(DrawingShape::Path)
}

/// Reads `x y [type]`.
fn corner(line: &str) -> Option<Corner> {
    let mut words = Words::new(line);
    let position = track_body::point_of(&mut words, false)?;
    let rounding = match words.word() {
        None | Some("0") => Rounding::Sharp,
        Some("1") => Rounding::Smooth,
        Some("2") => Rounding::Rounded,
        Some(_) => return None,
    };
    Some(Corner { position, rounding })
}
