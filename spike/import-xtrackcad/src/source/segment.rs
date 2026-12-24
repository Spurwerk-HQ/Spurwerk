// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::vec;

use crate::error::{RecordError, RecordProblem};
use crate::text::Fields;

use super::record::BodyLine;
use super::shape::{CompassArc, InchPoint};

/// The first segment format with a height after each point.
const FIRST_FORMAT_WITH_HEIGHT: u32 = 3;
const FULL_CIRCLE_DEG: f64 = 360.0;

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
    /// A piece of benchwork.
    Benchwork,
    /// A dimension line.
    Dimension,
}

/// A piece of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawingSegment {
    /// A line between two points.
    Line(LineUse, InchPoint, InchPoint),
    /// An arc or a circle.
    Arc(CompassArc),
    /// A cubic Bézier curve by its control points.
    Bezier([InchPoint; 4]),
    /// A line through several points.
    Polyline {
        /// The corners in their order.
        corners: Vec<InchPoint>,
        /// Whether the last corner joins the first.
        closed: bool,
    },
    /// A text at a point.
    Text(InchPoint, String),
}

/// A segment of an object. The paths of a turnout count segments of both kinds.
#[derive(Clone, Debug, PartialEq)]
pub enum ObjectSegment {
    /// Track.
    Track(TrackSegment),
    /// Drawing.
    Drawing(DrawingSegment),
}

impl ObjectSegment {
    /// Reads one segment and, for a polygon, its corners from the lines after it.
    ///
    /// Returns `None` for a record that is no segment.
    pub(crate) fn read(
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
        fields.skip(1);
        if letter == "Z" {
            return text(fields).map(|text| Some(Self::Drawing(text)));
        }
        fields.skip(1);
        let segment = match letter {
            "S" => Self::Track(TrackSegment::Straight(
                InchPoint::read(fields)?,
                InchPoint::read(fields)?,
            )),
            "C" => Self::Track(TrackSegment::Curve(arc(fields, 0)?)),
            "W" => Self::Track(TrackSegment::Bezier(control_points(fields)?)),
            "L" => Self::Drawing(straight_line(LineUse::Plain, fields, height)?),
            "Q" => Self::Drawing(straight_line(LineUse::TableEdge, fields, height)?),
            "B" => Self::Drawing(straight_line(LineUse::Benchwork, fields, height)?),
            "M" => Self::Drawing(straight_line(LineUse::Dimension, fields, height)?),
            "A" => Self::Drawing(DrawingSegment::Arc(arc(fields, height)?)),
            "G" => Self::Drawing(DrawingSegment::Arc(circle(fields)?)),
            "H" => Self::Drawing(DrawingSegment::Bezier(control_points(fields)?)),
            _ => Self::Drawing(polygon(fields, following)?),
        };
        Ok(Some(segment))
    }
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
) -> Result<DrawingSegment, RecordError> {
    let start = InchPoint::read(fields)?;
    fields.skip(height);
    Ok(DrawingSegment::Line(line_use, start, InchPoint::read(fields)?))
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

fn polygon(
    fields: &mut Fields,
    following: &mut vec::IntoIter<BodyLine>,
) -> Result<DrawingSegment, RecordError> {
    const OPEN_POLYLINE: i64 = 2;
    let count = fields.index("corners")?;
    let closed = fields.remaining() == 0 || fields.whole("polygon type")? != OPEN_POLYLINE;
    let mut corners = Vec::new();
    for _ in 0..count {
        let BodyLine { keyword, mut fields } =
            following.next().ok_or(fields.error(RecordProblem::Missing("corner")))?;
        let x = Fields::split(&keyword, fields.line())?.number("x")?;
        corners.push(InchPoint { x, y: fields.number("y")? });
    }
    Ok(DrawingSegment::Polyline { corners, closed })
}

/// Reads `x y rotation box size "text"`.
fn text(fields: &mut Fields) -> Result<DrawingSegment, RecordError> {
    let position = InchPoint::read(fields)?;
    fields.skip(3);
    Ok(DrawingSegment::Text(position, fields.text("text")?))
}
