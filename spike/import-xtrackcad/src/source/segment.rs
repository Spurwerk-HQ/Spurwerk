// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::vec;

use crate::error::{RecordError, RecordProblem};
use crate::style::Colour;
use crate::text::Fields;

use super::record::BodyLine;
use super::shape::{CompassArc, InchPoint};

/// The first segment format with a height after each point.
const FIRST_FORMAT_WITH_HEIGHT: u32 = 3;
const FULL_CIRCLE_DEG: f64 = 360.0;

/// Colour and width of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stroke {
    /// The colour.
    pub colour: Colour,
    /// The width in inches; 0 for the thinnest line, negative for a heavy one of constant width on
    /// the screen.
    pub width: f64,
}

/// A piece of a track centre line.
#[derive(Clone, Debug, PartialEq)]
pub enum TrackSegment {
    /// A straight between two points.
    Straight(InchPoint, InchPoint),
    /// A part of a circle.
    Curve(CompassArc),
    /// A cubic Bézier curve by its control points.
    Bezier([InchPoint; 4]),
}

/// What a line of a drawing stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineUse {
    /// An ordinary line.
    Plain,
    /// An edge of the table.
    TableEdge,
    /// A piece of benchwork with the code of its timber.
    Benchwork(Option<u32>),
    /// A dimension line.
    Dimension,
}

/// How the corner of a line is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rounding {
    /// As it is.
    Sharp,
    /// As a curve from the middle of one side to the middle of the other.
    Smooth,
    /// As a curve that starts and ends half the shorter side away from the corner.
    Rounded,
}

/// A corner of a line through several points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    /// Where it lies.
    pub position: InchPoint,
    /// How it is drawn.
    pub rounding: Rounding,
}

/// The form of a drawn shape.
#[derive(Clone, Debug, PartialEq)]
pub enum ShapeForm {
    /// A line between two points.
    Line(LineUse, InchPoint, InchPoint),
    /// An arc or a circle.
    Arc(CompassArc),
    /// A cubic Bézier curve by its control points.
    Bezier([InchPoint; 4]),
    /// A line through several points.
    Polyline {
        /// The corners in their order.
        corners: Vec<Corner>,
        /// Whether the last corner joins the first.
        closed: bool,
    },
}

/// A drawn shape.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnShape {
    /// Its form.
    pub form: ShapeForm,
    /// Its colour and line width.
    pub stroke: Stroke,
    /// Whether its area is filled.
    pub is_filled: bool,
}

/// A drawn text.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnText {
    /// Where it starts.
    pub position: InchPoint,
    /// The text.
    pub text: String,
    /// The colour.
    pub colour: Colour,
    /// The font size in points, of which 144 are an inch on the layout.
    pub size: f64,
    /// By how much it is turned clockwise from the x axis.
    pub rotation_deg: f64,
    /// Whether a frame surrounds it.
    pub is_framed: bool,
}

/// A piece of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawingSegment {
    /// A shape.
    Shape(DrawnShape),
    /// A text.
    Text(DrawnText),
}

/// A segment of an object. The paths of a turnout count segments of both kinds.
#[derive(Clone, Debug, PartialEq)]
pub enum ObjectSegment {
    /// Track with the colour and width of its line.
    Track(TrackSegment, Stroke),
    /// Drawing.
    Drawing(DrawingSegment),
}

impl ObjectSegment {
    /// Reads one segment and, for a polygon, its corners from the lines after it.
    ///
    /// Returns `None` for a record that is no segment.
    pub(super) fn read(
        line: BodyLine,
        following: &mut vec::IntoIter<BodyLine>,
    ) -> Result<Option<Self>, RecordError> {
        let BodyLine { keyword, mut fields } = line;
        let letter = keyword.trim_end_matches(|digit: char| digit.is_ascii_digit());
        let format: u32 = keyword.trim_start_matches(letter).parse().unwrap_or(0);
        let height = usize::from(format >= FIRST_FORMAT_WITH_HEIGHT);
        let fields = &mut fields;
        if !matches!(
            letter,
            "S" | "C" | "W" | "L" | "Q" | "B" | "M" | "A" | "G" | "H" | "F" | "Y" | "Z"
        ) {
            return Ok(None);
        }
        let colour = colour(fields)?;
        if letter == "Z" {
            return text(fields, colour).map(|text| Some(Self::Drawing(text)));
        }
        let stroke = Stroke { colour, width: fields.number("line width")? };
        let form = match letter {
            "S" => {
                let straight =
                    TrackSegment::Straight(InchPoint::read(fields)?, InchPoint::read(fields)?);
                return Ok(Some(Self::Track(straight, stroke)));
            }
            "C" => return Ok(Some(Self::Track(TrackSegment::Curve(arc(fields, 0)?), stroke))),
            "W" => {
                let bezier = TrackSegment::Bezier(control_points(fields)?);
                return Ok(Some(Self::Track(bezier, stroke)));
            }
            "L" => straight_line(LineUse::Plain, fields, height)?,
            "Q" => straight_line(LineUse::TableEdge, fields, height)?,
            "B" => benchwork(fields, height)?,
            "M" => straight_line(LineUse::Dimension, fields, height)?,
            "A" => ShapeForm::Arc(arc(fields, height)?),
            "G" => ShapeForm::Arc(circle(fields)?),
            "H" => ShapeForm::Bezier(control_points(fields)?),
            _ => polygon(fields, following)?,
        };
        let is_filled = matches!(letter, "F" | "G");
        Ok(Some(Self::Drawing(DrawingSegment::Shape(DrawnShape { form, stroke, is_filled }))))
    }
}

/// Reads a colour, whose lower 24 bits are red, green and blue.
pub(super) fn colour(fields: &mut Fields) -> Result<Colour, RecordError> {
    let [_, red, green, blue] = fields.index("colour")?.to_be_bytes();
    Ok(Colour { red, green, blue })
}

pub(super) fn control_points(fields: &mut Fields) -> Result<[InchPoint; 4], RecordError> {
    Ok([
        InchPoint::read(fields)?,
        InchPoint::read(fields)?,
        InchPoint::read(fields)?,
        InchPoint::read(fields)?,
    ])
}

fn straight_line(
    line_use: LineUse,
    fields: &mut Fields,
    height: usize,
) -> Result<ShapeForm, RecordError> {
    let start = InchPoint::read(fields)?;
    fields.skip(height);
    Ok(ShapeForm::Line(line_use, start, InchPoint::read(fields)?))
}

fn benchwork(fields: &mut Fields, height: usize) -> Result<ShapeForm, RecordError> {
    let start = InchPoint::read(fields)?;
    fields.skip(height);
    let end = InchPoint::read(fields)?;
    fields.skip(height);
    let timber = if fields.remaining() > 0 { Some(fields.index("timber")?) } else { None };
    Ok(ShapeForm::Line(LineUse::Benchwork(timber), start, end))
}

/// Reads an arc. The sign of its radius only tells the direction of travel, not the shape.
fn arc(fields: &mut Fields, height: usize) -> Result<CompassArc, RecordError> {
    let radius = fields.number("radius")?.abs();
    let centre = InchPoint::read(fields)?;
    fields.skip(height);
    Ok(CompassArc {
        centre,
        radius,
        start_deg: fields.number("start angle")?,
        swing_deg: fields.number("swing")?,
    })
}

fn circle(fields: &mut Fields) -> Result<CompassArc, RecordError> {
    Ok(CompassArc {
        radius: fields.number("radius")?.abs(),
        centre: InchPoint::read(fields)?,
        start_deg: 0.0,
        swing_deg: FULL_CIRCLE_DEG,
    })
}

/// Reads `corners [type]` and the lines `x y [corner-type]` after it.
fn polygon(
    fields: &mut Fields,
    following: &mut vec::IntoIter<BodyLine>,
) -> Result<ShapeForm, RecordError> {
    const OPEN_POLYLINE: i64 = 2;
    let count = fields.index("corners")?;
    let closed = fields.remaining() == 0 || fields.whole("polygon type")? != OPEN_POLYLINE;
    let mut corners = Vec::new();
    for _ in 0..count {
        let BodyLine { keyword, mut fields } =
            following.next().ok_or(fields.error(RecordProblem::Missing("corner")))?;
        let x = Fields::split(&keyword, fields.line())?.number("x")?;
        let position = InchPoint { x, y: fields.number("y")? };
        corners.push(Corner { position, rounding: rounding(&mut fields)? });
    }
    Ok(ShapeForm::Polyline { corners, closed })
}

/// Reads the type of a corner; older formats have none.
fn rounding(fields: &mut Fields) -> Result<Rounding, RecordError> {
    if fields.remaining() == 0 {
        return Ok(Rounding::Sharp);
    }
    match fields.whole("corner type")? {
        0 => Ok(Rounding::Sharp),
        1 => Ok(Rounding::Smooth),
        2 => Ok(Rounding::Rounded),
        _ => Err(fields.error(RecordProblem::Number("corner type"))),
    }
}

/// Reads `x y rotation frame size "text"`.
fn text(fields: &mut Fields, colour: Colour) -> Result<DrawingSegment, RecordError> {
    Ok(DrawingSegment::Text(DrawnText {
        position: InchPoint::read(fields)?,
        colour,
        rotation_deg: fields.number("rotation")?,
        is_framed: fields.whole("frame")? != 0,
        size: fields.number("font size")?,
        text: fields.text("text")?,
    }))
}
