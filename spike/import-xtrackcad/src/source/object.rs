// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::{RecordError, RecordProblem};
use crate::text::Fields;

use super::endpoint::Endpoint;
use super::record::{BodyLine, Record};
use super::segment::{self, DrawingSegment, LineUse, ObjectSegment, TrackSegment};
use super::shape::{Easement, EasementForm, InchPoint, Side};

/// The bit of the visibility field that shows a track. Version 7 writes -1 for a visible track.
const VISIBLE_BIT: i64 = 0b10;
/// The layer that the main note of a layout belongs to.
const MAIN_NOTE: &str = "MAIN";

/// The three texts that name an article.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Title {
    /// The manufacturer.
    pub manufacturer: String,
    /// The name or description.
    pub description: String,
    /// The article number.
    pub part: String,
}

impl Title {
    /// Reads `manufacturer`, `description` and `part` between tabs; a text without a tab is a
    /// description.
    pub(super) fn parse(text: &str) -> Self {
        if !text.contains('\t') {
            return Self { description: text.trim().to_owned(), ..Self::default() };
        }
        let mut parts = text.split('\t').map(|part| part.trim().to_owned());
        let mut next = || parts.next().unwrap_or_default();
        Self { manufacturer: next(), description: next(), part: next() }
    }
}

/// The lengths to which an adjustable track piece can be set, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adjustable {
    /// The smallest length.
    pub shortest: f64,
    /// The largest length.
    pub longest: f64,
}

/// A piece built from segments that are placed as a whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Compound {
    /// What it is.
    pub title: Title,
    /// Where the origin of the segments lies.
    pub origin: InchPoint,
    /// By how much the segments are turned clockwise.
    pub rotation_deg: f64,
    /// The named paths, each a list of runs of segment numbers counted from 1.
    pub paths: Vec<(String, Vec<Vec<usize>>)>,
    /// Track and drawing in the order of the file.
    pub segments: Vec<ObjectSegment>,
}

/// The curve of a track object.
#[derive(Clone, Debug, PartialEq)]
pub enum TrackShape {
    /// A straight between the two ends.
    Straight,
    /// A part of a circle between the two ends.
    Curve {
        /// The centre of the circle.
        centre: InchPoint,
        /// The radius.
        radius: f64,
        /// The full turns of a helix in addition to the arc between the ends.
        turns: u32,
    },
    /// A transition curve.
    Easement(Easement),
    /// A chain of Bézier curves from the first end to the second.
    Beziers(Vec<[InchPoint; 4]>),
    /// Sectional track, a turnout or a crossing.
    Compound(Compound),
    /// A turntable, whose track is not part of the file.
    Turntable,
}

/// A track object.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// The name of the scale.
    pub scale: String,
    /// Whether the track is hidden, such as in a tunnel.
    pub is_hidden: bool,
    /// The ends in the order of the file.
    pub ends: Vec<Endpoint>,
    /// The curve.
    pub shape: TrackShape,
}

/// A building or another object without track.
#[derive(Clone, Debug, PartialEq)]
pub struct Structure {
    /// The object as a placed group of segments.
    pub compound: Compound,
}

/// A note.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// Where it lies; `None` for the note about the whole layout.
    pub position: Option<InchPoint>,
    /// The text.
    pub text: String,
}

/// What an object is.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Track.
    Track(Track),
    /// A building or the like.
    Structure(Structure),
    /// A drawing.
    Drawing {
        /// Where the origin of the segments lies.
        origin: InchPoint,
        /// By how much the segments are turned clockwise.
        rotation_deg: f64,
        /// The segments.
        segments: Vec<DrawingSegment>,
    },
    /// A note.
    Note(Note),
    /// A vehicle of the car inventory.
    Vehicle,
    /// A record this importer does not take over, by its keyword.
    Other(String),
}

/// An object of the layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    /// The line where it starts, counted from 1.
    pub line: usize,
    /// The number by which other objects name it.
    pub index: u32,
    /// The number of its layer.
    pub layer: u32,
    /// What it is.
    pub content: Content,
}

impl Object {
    pub(crate) fn from_record(record: Record) -> Result<Self, RecordError> {
        let Record { keyword, mut fields, body, prose } = record;
        let line = fields.line();
        let content = match keyword.as_str() {
            "CAR" => Content::Vehicle,
            "STRAIGHT" | "CURVE" | "JOINT" | "BEZIER" | "CORNU" | "TURNOUT" | "TURNTABLE"
            | "STRUCTURE" | "DRAW" | "BZRLIN" | "TABLEEDGE" | "TEXT" => {
                let index = fields.index("index")?;
                let layer = fields.index("layer")?;
                fields.skip(3);
                let content = placed_content(&keyword, &mut fields, body)?;
                return Ok(Self { line, index, layer, content });
            }
            "NOTE" => return note(&mut fields, prose),
            _ => Content::Other(keyword),
        };
        Ok(Self { line, index: 0, layer: 0, content })
    }
}

/// Reads what follows `index layer 0 0 0`.
fn placed_content(
    keyword: &str,
    fields: &mut Fields,
    body: Vec<BodyLine>,
) -> Result<Content, RecordError> {
    match keyword {
        "DRAW" => {
            let origin = InchPoint::read(fields)?;
            fields.skip(1);
            let rotation_deg = fields.number("angle")?;
            let segments = drawing_segments(Body::read(body)?.segments);
            return Ok(Content::Drawing { origin, rotation_deg, segments });
        }
        "TABLEEDGE" => {
            let (start, end) = (InchPoint::read(fields)?, InchPoint::read(fields)?);
            return Ok(unplaced(DrawingSegment::Line(LineUse::TableEdge, start, end)));
        }
        "TEXT" => {
            let position = InchPoint::read(fields)?;
            fields.skip(1);
            return Ok(unplaced(DrawingSegment::Text(position, fields.text("text")?)));
        }
        _ => {}
    }
    let scale = fields.text("scale")?;
    let visibility = fields.whole("visibility")?;
    let shape = match keyword {
        "BZRLIN" => {
            return Ok(unplaced(DrawingSegment::Bezier(segment::control_points(fields)?)));
        }
        "STRUCTURE" => {
            let compound = compound(fields, Body::read(body)?)?;
            return Ok(Content::Structure(Structure { compound }));
        }
        "CURVE" => {
            let centre = InchPoint::read(fields)?;
            fields.skip(1);
            let radius = fields.number("radius")?;
            let shape = TrackShape::Curve { centre, radius, turns: fields.index("turns")? };
            return two_ended(scale, visibility, shape, Body::read(body)?, fields);
        }
        "STRAIGHT" => TrackShape::Straight,
        "JOINT" => TrackShape::Easement(easement(fields)?),
        "BEZIER" => TrackShape::Beziers(vec![segment::control_points(fields)?]),
        "CORNU" => {
            let body = Body::read(body)?;
            let shape = TrackShape::Beziers(body.beziers());
            return two_ended(scale, visibility, shape, body, fields);
        }
        "TURNTABLE" => {
            let body = Body::read(body)?;
            return Ok(track(scale, visibility, TrackShape::Turntable, body.ends));
        }
        _ => {
            let mut body = Body::read(body)?;
            let ends = std::mem::take(&mut body.ends);
            let shape = TrackShape::Compound(compound(fields, body)?);
            return Ok(track(scale, visibility, shape, ends));
        }
    };
    two_ended(scale, visibility, shape, Body::read(body)?, fields)
}

fn track(scale: String, visibility: i64, shape: TrackShape, ends: Vec<Endpoint>) -> Content {
    Content::Track(Track { scale, is_hidden: visibility & VISIBLE_BIT == 0, ends, shape })
}

fn two_ended(
    scale: String,
    visibility: i64,
    shape: TrackShape,
    body: Body,
    fields: &Fields,
) -> Result<Content, RecordError> {
    if body.ends.len() != 2 {
        return Err(fields.error(RecordProblem::Endpoints));
    }
    if matches!(&shape, TrackShape::Beziers(chain) if chain.is_empty()) {
        return Err(fields.error(RecordProblem::Geometry));
    }
    Ok(track(scale, visibility, shape, body.ends))
}

fn unplaced(segment: DrawingSegment) -> Content {
    Content::Drawing { origin: InchPoint::default(), rotation_deg: 0.0, segments: vec![segment] }
}

/// Reads `x y [height] rotation "title"`; version 7 has no height.
fn compound(fields: &mut Fields, body: Body) -> Result<Compound, RecordError> {
    const FIELDS_WITH_HEIGHT: usize = 5;
    let has_height = fields.remaining() >= FIELDS_WITH_HEIGHT;
    let origin = InchPoint::read(fields)?;
    fields.skip(usize::from(has_height));
    Ok(Compound {
        origin,
        rotation_deg: fields.number("angle")?,
        title: Title::parse(&fields.text("title")?),
        paths: body.paths,
        segments: body.segments,
    })
}

/// Reads `from to radius length flipped negated s-curve x y height angle`.
fn easement(fields: &mut Fields) -> Result<Easement, RecordError> {
    let from = fields.number("start distance")?;
    let to = fields.number("end distance")?;
    let radius = fields.number("radius")?;
    let length = fields.number("length")?;
    if radius <= 0.0 || length <= 0.0 {
        return Err(fields.error(RecordProblem::Geometry));
    }
    let is_flipped = fields.whole("flipped")? != 0;
    let side = if fields.whole("negated")? != 0 { Side::Left } else { Side::Right };
    let form = match (fields.whole("s-curve")? != 0, is_flipped) {
        (true, _) => EasementForm::SCurve,
        (false, true) => EasementForm::Flipped,
        (false, false) => EasementForm::Single,
    };
    let origin = InchPoint::read(fields)?;
    fields.skip(1);
    let axis_deg = fields.number("angle")?;
    Ok(Easement { origin, axis_deg, from, to, radius, length, side, form })
}

/// Reads `index layer 0 0 x y …`, with `MAIN` as the index of the note about the layout. The text
/// follows on lines of its own up to version 11 and in quotes from version 12 on.
fn note(fields: &mut Fields, prose: String) -> Result<Object, RecordError> {
    let line = fields.line();
    let name = fields.text("index")?;
    let layer = fields.index("layer")?;
    fields.skip(2);
    let position = InchPoint::read(fields)?;
    fields.skip(2);
    let text = if fields.remaining() > 0 { fields.text("text")? } else { prose };
    let position = (name != MAIN_NOTE).then_some(position);
    let index = name.parse().unwrap_or(0);
    Ok(Object { line, index, layer, content: Content::Note(Note { position, text }) })
}

fn drawing_segments(segments: Vec<ObjectSegment>) -> Vec<DrawingSegment> {
    segments
        .into_iter()
        .filter_map(|segment| match segment {
            ObjectSegment::Drawing(segment) => Some(segment),
            ObjectSegment::Track(_) => None,
        })
        .collect()
}

/// The indented lines of an object, sorted by what they are.
#[derive(Default)]
pub(super) struct Body {
    pub(super) ends: Vec<Endpoint>,
    pub(super) paths: Vec<(String, Vec<Vec<usize>>)>,
    pub(super) segments: Vec<ObjectSegment>,
    pub(super) adjustable: Option<Adjustable>,
}

impl Body {
    pub(super) fn read(lines: Vec<BodyLine>) -> Result<Self, RecordError> {
        let mut body = Self::default();
        let mut lines = lines.into_iter();
        while let Some(mut line) = lines.next() {
            match line.keyword.as_str() {
                "T" | "E" | "T4" | "E4" => {
                    body.ends.push(Endpoint::read(&line.keyword, &mut line.fields)?);
                }
                "P" => body.paths.push(path(&mut line.fields)?),
                "X" => body.adjustable = adjustable(&mut line.fields)?.or(body.adjustable),
                _ => body.segments.extend(ObjectSegment::read(line, &mut lines)?),
            }
        }
        Ok(body)
    }

    fn beziers(&self) -> Vec<[InchPoint; 4]> {
        self.segments
            .iter()
            .filter_map(|segment| match segment {
                ObjectSegment::Track(TrackSegment::Bezier(points)) => Some(*points),
                ObjectSegment::Track(TrackSegment::Straight(..) | TrackSegment::Curve(_))
                | ObjectSegment::Drawing(_) => None,
            })
            .collect()
    }
}

/// Reads `adjustable shortest longest`; other special records say nothing about track.
fn adjustable(fields: &mut Fields) -> Result<Option<Adjustable>, RecordError> {
    if fields.text("special kind")? != "adjustable" {
        return Ok(None);
    }
    let shortest = fields.number("shortest length")?;
    Ok(Some(Adjustable { shortest, longest: fields.number("longest length")? }))
}

/// Reads `"name" 1 2 0 3 4`: segment numbers from 1, a 0 between runs that do not touch, and a sign
/// that only tells the direction of travel.
fn path(fields: &mut Fields) -> Result<(String, Vec<Vec<usize>>), RecordError> {
    let name = fields.text("path name")?;
    let mut runs = vec![Vec::new()];
    while fields.remaining() > 0 {
        let number = fields.whole("segment number")?.unsigned_abs();
        if number == 0 {
            runs.push(Vec::new());
        } else if let Some(run) = runs.last_mut() {
            let number = usize::try_from(number).ok();
            run.push(number.ok_or(fields.error(RecordProblem::Number("segment number")))?);
        }
    }
    runs.retain(|run| !run.is_empty());
    Ok((name, runs))
}
