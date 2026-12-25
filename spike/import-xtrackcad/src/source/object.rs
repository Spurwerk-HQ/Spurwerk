// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::{RecordError, RecordProblem};
use crate::omission::{Omission, Omissions};
use crate::style::{Colour, LineType};
use crate::text::Fields;

use super::body::Body;
use super::endpoint::Endpoint;
use super::note::Note;
use super::record::{BodyLine, Record};
use super::segment::{
    self, DrawingSegment, DrawnShape, DrawnText, LineUse, ObjectSegment, ShapeForm, Stroke,
};
use super::shape::{Easement, EasementForm, InchPoint, Side};
use super::vehicle::InventoryRecord;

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
    /// A turntable.
    Turntable {
        /// The centre of the pit.
        centre: InchPoint,
        /// The radius of the pit.
        radius: f64,
        /// The number of the end the bridge points to, counted from 0.
        current_end: u32,
    },
}

/// How a track lies and is shown, as the bits of the visibility field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackFlags(i64);

impl TrackFlags {
    const VISIBLE: i64 = 0b0_0010;
    const NO_SLEEPERS: i64 = 0b0_0100;
    const BRIDGE: i64 = 0b0_1000;
    const ROADBED: i64 = 0b1_0000;

    /// Version 7 writes -1 for a visible track, and has no other flag.
    fn new(field: i64) -> Self {
        Self(if field < 0 { Self::VISIBLE } else { field })
    }

    /// Whether the track is hidden, such as in a tunnel.
    #[must_use]
    pub fn is_hidden(self) -> bool {
        self.0 & Self::VISIBLE == 0
    }

    /// Whether it is drawn with sleepers.
    #[must_use]
    pub fn has_sleepers(self) -> bool {
        self.0 & Self::NO_SLEEPERS == 0
    }

    /// Whether it lies on a bridge.
    #[must_use]
    pub fn is_on_bridge(self) -> bool {
        self.0 & Self::BRIDGE != 0
    }

    /// Whether it lies on roadbed.
    #[must_use]
    pub fn has_roadbed(self) -> bool {
        self.0 & Self::ROADBED != 0
    }
}

/// A track object.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// The name of the scale.
    pub scale: String,
    /// How it lies and is shown.
    pub flags: TrackFlags,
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
    /// The pattern of its lines.
    pub line_type: LineType,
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
        /// The pattern of its lines.
        line_type: LineType,
        /// The segments.
        segments: Vec<DrawingSegment>,
    },
    /// A note.
    Note(Note),
    /// A vehicle of the car inventory.
    Vehicle(Box<InventoryRecord>),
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
    /// What the reader left out.
    pub omitted: Omissions,
}

impl Object {
    pub(crate) fn from_record(record: Record) -> Result<Self, RecordError> {
        let Record { keyword, mut fields, body, prose } = record;
        let line = fields.line();
        let mut omitted = Omissions::default();
        let (index, layer, content) = match keyword.as_str() {
            "CAR" => {
                let vehicle = InventoryRecord::read(fields, prose, &mut omitted)?;
                (0, 0, Content::Vehicle(Box::new(vehicle)))
            }
            "NOTE" => {
                let (index, layer, note) = Note::read(fields, prose)?;
                (index, layer, Content::Note(note))
            }
            "STRAIGHT" | "CURVE" | "JOINT" | "BEZIER" | "CORNU" | "TURNOUT" | "TURNTABLE"
            | "STRUCTURE" | "DRAW" | "BZRLIN" | "TABLEEDGE" | "TEXT" => {
                let index = fields.index("index")?;
                let layer = fields.index("layer")?;
                let content = placed_content(&keyword, &mut fields, body, &mut omitted)?;
                (index, layer, content)
            }
            _ => (0, 0, Content::Other(keyword)),
        };
        Ok(Self { line, index, layer, content, omitted })
    }
}

/// Reads what follows `index layer`: display options, colour and line width, which only `BZRLIN`
/// uses, and the content.
fn placed_content(
    keyword: &str,
    fields: &mut Fields,
    body: Vec<BodyLine>,
    omitted: &mut Omissions,
) -> Result<Content, RecordError> {
    let options = fields.whole("display options")?;
    let line_type = match keyword {
        "DRAW" | "STRUCTURE" => line_type(options),
        _ => None,
    };
    if options != 0 && line_type.is_none_or(|(_, has_more)| has_more) {
        omitted.add(Omission::DisplayOption);
    }
    let line_type = line_type.map_or(LineType::Solid, |(line_type, _)| line_type);
    let stroke = Stroke { colour: segment::colour(fields)?, width: fields.number("line width")? };
    match keyword {
        "DRAW" => {
            let origin = InchPoint::read(fields)?;
            fields.skip(1);
            let rotation_deg = fields.number("angle")?;
            let segments = Body::read(body, omitted)?.into_drawing();
            return Ok(Content::Drawing { origin, rotation_deg, line_type, segments });
        }
        "TABLEEDGE" => {
            let (start, end) = (InchPoint::read(fields)?, InchPoint::read(fields)?);
            return Ok(shape(ShapeForm::Line(LineUse::TableEdge, start, end), stroke));
        }
        "TEXT" => return text(fields, stroke.colour),
        _ => {}
    }
    let scale = fields.text("scale")?;
    let flags = TrackFlags::new(fields.whole("visibility")?);
    match keyword {
        "BZRLIN" => return Ok(shape(ShapeForm::Bezier(segment::control_points(fields)?), stroke)),
        "STRUCTURE" => {
            let compound = compound(fields, Body::read(body, omitted)?)?;
            return Ok(Content::Structure(Structure { compound, line_type }));
        }
        _ => {}
    }
    if stroke != Stroke::default() {
        omitted.add(Omission::TrackAppearance);
    }
    let (ends, shape) = track(keyword, fields, body, omitted)?;
    Ok(Content::Track(Track { scale, flags, ends, shape }))
}

/// Takes the line type from the lowest bits of the display options, and tells whether other bits
/// are set. Returns `None` for an unknown type.
fn line_type(options: i64) -> Option<(LineType, bool)> {
    const TYPE_MASK: i64 = 0b111;
    let line_type = match options & TYPE_MASK {
        0 => LineType::Solid,
        1 => LineType::Dashed,
        2 => LineType::Dotted,
        3 => LineType::DashDot,
        4 => LineType::DashDotDot,
        5 => LineType::Centre,
        6 => LineType::Phantom,
        _ => return None,
    };
    Some((line_type, options & !TYPE_MASK != 0))
}

/// Reads the ends and the curve of a track object.
fn track(
    keyword: &str,
    fields: &mut Fields,
    body: Vec<BodyLine>,
    omitted: &mut Omissions,
) -> Result<(Vec<Endpoint>, TrackShape), RecordError> {
    let mut body = Body::read(body, omitted)?;
    let ends = std::mem::take(&mut body.ends);
    let shape = match keyword {
        "CURVE" => {
            let centre = InchPoint::read(fields)?;
            fields.skip(1);
            let radius = fields.number("radius")?;
            TrackShape::Curve { centre, radius, turns: fields.index("turns")? }
        }
        "STRAIGHT" => TrackShape::Straight,
        "JOINT" => TrackShape::Easement(easement(fields)?),
        "BEZIER" => TrackShape::Beziers(vec![segment::control_points(fields)?]),
        "CORNU" => TrackShape::Beziers(body.beziers()),
        "TURNTABLE" => {
            let centre = InchPoint::read(fields)?;
            fields.skip(1);
            let radius = fields.number("radius")?;
            let current_end = fields.index("current end")?;
            return Ok((ends, TrackShape::Turntable { centre, radius, current_end }));
        }
        _ => {
            body.omit_track_strokes(omitted);
            return Ok((ends, TrackShape::Compound(compound(fields, body)?)));
        }
    };
    if ends.len() != 2 {
        return Err(fields.error(RecordProblem::Endpoints));
    }
    if matches!(&shape, TrackShape::Beziers(chain) if chain.is_empty()) {
        return Err(fields.error(RecordProblem::Geometry));
    }
    Ok((ends, shape))
}

fn shape(form: ShapeForm, stroke: Stroke) -> Content {
    unplaced(DrawingSegment::Shape(DrawnShape { form, stroke, is_filled: false }))
}

/// Reads `x y rotation "text" size`.
fn text(fields: &mut Fields, colour: Colour) -> Result<Content, RecordError> {
    Ok(unplaced(DrawingSegment::Text(DrawnText {
        position: InchPoint::read(fields)?,
        colour,
        rotation_deg: fields.number("rotation")?,
        text: fields.text("text")?,
        size: fields.number("font size")?,
        is_framed: false,
    })))
}

fn unplaced(segment: DrawingSegment) -> Content {
    Content::Drawing {
        origin: InchPoint::default(),
        rotation_deg: 0.0,
        line_type: LineType::Solid,
        segments: vec![segment],
    }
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
