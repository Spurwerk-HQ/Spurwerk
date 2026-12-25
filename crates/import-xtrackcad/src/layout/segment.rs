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
use spwk_track::api::Purpose;

use super::corners;
use super::corners::Corner;
use super::corners::Course;
use super::corners::Rounding;
use super::layer_line;
use super::timber;
use crate::format_version::FormatVersion;
use crate::segment_kind::SegmentKind;
use crate::track_body;
use crate::track_body::Arc;
use crate::words::Words;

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
            drawing: shape.map(|shape| NewDrawing {
                look,
                ..shape.into()
            }),
        }
    }

    fn standing_for(self, purpose: Purpose) -> Self {
        let drawing = self
            .drawing
            .map(|drawing| NewDrawing { purpose, ..drawing });
        Self { drawing, ..self }
    }

    fn without(self, what: LeftOut) -> Self {
        Self {
            left_out: self.left_out.or(Some(what)),
            ..self
        }
    }
}

/// Reads the segment in `line`, of which `following` begins with the corners if it is a polygon;
/// `None` if it cannot be read.
pub(super) fn read(line: &str, following: &[&str], pattern: LineType) -> Option<Segment> {
    let words = &mut Words::new(line);
    let kind = SegmentKind::read(words)?;
    let has_heights = kind.has_heights();
    match kind.letter {
        'Z' => return text(words),
        // Ends, paths and remarks, which only track needs.
        'D' | 'E' | 'P' | 'T' | 'U' | 'X' => return Some(Segment::default()),
        _ => {}
    }
    let look = look(words, pattern)?;
    Some(match kind.letter {
        'L' => {
            let line = DrawingShape::Line(ends(words, has_heights)?);
            Segment::new(Some(line), look)
        }
        'Q' => table_edge(words, look, has_heights)?,
        'B' => benchwork(words, look, has_heights)?,
        'M' => {
            let ends = ends(words, has_heights)?;
            Segment::new(Some(dimension(ends)), look)
        }
        'A' => Segment::new(arc(Arc::read(words, has_heights)?), look),
        'G' => {
            let radius = Length::from_inches(words.number()?.abs());
            let centre = track_body::point_of(words, false)?;
            let look = DrawingLook {
                is_filled: true,
                ..look
            };
            Segment::new(Some(circle(centre, radius)), look)
        }
        'H' => bezier(words, look)?,
        'F' | 'Y' => {
            let is_filled = kind.letter == 'F';
            let count = usize::try_from(words.index()?).ok()?;
            let is_open = !is_filled && kind.has_details() && words.flags() == Some(OPEN);
            let corners = following.get(..count)?.iter();
            let corners = corners.map(|line| corner(line, kind));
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
        'C' | 'J' | 'S' | 'W' => Segment::new(None, look),
        _ => return None,
    })
}

/// The pattern with this number.
pub(super) const fn pattern(number: u32) -> Option<LineType> {
    Some(match number {
        0 => LineType::Solid,
        1 => LineType::Dashed,
        2 => LineType::Dotted,
        3 => LineType::DashDot,
        4 => LineType::DashDotDot,
        5 => LineType::Centre,
        6 => LineType::Phantom,
        _ => return None,
    })
}

/// A black line of the usual width.
pub(super) const fn plain_look(line: LineType) -> DrawingLook {
    DrawingLook {
        colour: Some(Colour([0; 3])),
        width: LineWidth::Usual,
        line,
        is_filled: false,
    }
}

/// Reads `colour width`.
fn look(words: &mut Words<'_>, line: LineType) -> Option<DrawingLook> {
    let colour = layer_line::colour(words.index()?);
    let width = words.width()?;
    Some(DrawingLook {
        colour: Some(colour),
        width: if width > 0.0 {
            LineWidth::Real(Length::from_inches(width))
        } else if width < 0.0 {
            LineWidth::Heavy
        } else {
            LineWidth::Usual
        },
        ..plain_look(line)
    })
}

/// Reads the ends of an edge of the table.
pub(super) fn table_edge(
    words: &mut Words<'_>,
    look: DrawingLook,
    has_heights: bool,
) -> Option<Segment> {
    let line = DrawingShape::Line(ends(words, has_heights)?);
    Some(Segment::new(Some(line), look).standing_for(Purpose::TableEdge))
}

/// Reads `x y [height] x y [height] [timber]`.
fn benchwork(words: &mut Words<'_>, look: DrawingLook, has_heights: bool) -> Option<Segment> {
    let line = DrawingShape::Line(ends(words, has_heights)?);
    if has_heights {
        let _height = words.number();
    }
    let code = words.flags().unwrap_or_default();
    let timber = timber::timber(code);
    let segment = Segment::new(Some(line), look).standing_for(Purpose::Benchwork(timber));
    Some(if code != 0 && timber.is_none() {
        segment.without(LeftOut::Timber)
    } else {
        segment
    })
}

/// Reads `colour width scale visibility`, the four points of a curve and its pattern.
pub(super) fn single_bezier(words: &mut Words<'_>) -> Option<Segment> {
    let look = look(words, LineType::Solid)?;
    let _scale = words.word()?;
    let _visibility = words.flags()?;
    let segment = bezier(words, look)?;
    let line = pattern(words.index().unwrap_or_default())?;
    let drawing = segment.drawing.map(|drawing| NewDrawing {
        look: DrawingLook { line, ..look },
        ..drawing
    });
    Some(Segment { drawing, ..segment })
}

/// Reads the four points of a curve.
fn bezier(words: &mut Words<'_>, look: DrawingLook) -> Option<Segment> {
    let mut points = *words;
    points.numbers::<8>()?;
    let curve = track_body::bezier(words);
    Some(Segment::new(
        curve.and_then(|curve| path(vec![curve])),
        look,
    ))
}

/// Reads `colour x y rotation frame size "text" [ground colour]`.
fn text(words: &mut Words<'_>) -> Option<Segment> {
    let colour = layer_line::colour(words.index()?);
    let start = text_start(words)?;
    let has_frame = words.flags()? != 0;
    let size = words.number()?;
    let segment = label(start, words.escaped_text()?, size, colour);
    let has_ground = words.flags().is_some_and(|ground| ground != 0);
    Some(if has_frame {
        segment.without(LeftOut::TextFrames)
    } else if has_ground {
        segment.without(LeftOut::TextLook)
    } else {
        segment
    })
}

/// Reads `[colour 0 0] x y [rotation] "text" size`. Before the version with heights the texts were
/// black and level.
pub(super) fn single_text(words: &mut Words<'_>, version: FormatVersion) -> Option<Segment> {
    let mut colour = Colour([0; 3]);
    if version.has_layers() {
        let first = words.index()?;
        if version.has_heights() {
            colour = layer_line::colour(first);
        }
        let _unused: [f64; 2] = words.numbers()?;
    }
    let start = if version.has_heights() {
        text_start(words)?
    } else {
        Pose::new(track_body::point_of(words, false)?, Angle::ZERO)
    };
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

/// Reads `x y [type]` of a corner of a polygon of this kind.
fn corner(line: &str, kind: SegmentKind) -> Option<Corner> {
    let mut words = Words::new(line);
    let position = track_body::point_of(&mut words, false)?;
    let rounding = if kind.has_details() {
        match words.index() {
            None | Some(0) => Rounding::Sharp,
            Some(1) => Rounding::Smooth,
            Some(2) => Rounding::Rounded,
            Some(_) => return None,
        }
    } else {
        Rounding::Sharp
    };
    Some(Corner { position, rounding })
}
