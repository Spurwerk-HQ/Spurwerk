// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::{RecordError, RecordProblem};
use crate::omission::{Omission, Omissions};
use crate::text::Fields;

use super::endpoint::{Elevation, Endpoint};
use super::record::BodyLine;
use super::segment::{DrawingSegment, ObjectSegment, Stroke, TrackSegment};
use super::shape::InchPoint;

/// The lengths to which an adjustable track piece can be set, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adjustable {
    /// The smallest length.
    pub shortest: f64,
    /// The largest length.
    pub longest: f64,
}

/// A height in which a pier is made.
#[derive(Clone, Debug, PartialEq)]
pub struct Pier {
    /// The height in inches.
    pub height: f64,
    /// The name of the pier of this height.
    pub name: String,
}

/// A record that says something special about an article.
enum Special {
    Adjustable(Adjustable),
    Piers(Vec<Pier>),
    Unknown,
}

/// The indented lines of an object, sorted by what they are.
#[derive(Default)]
pub(super) struct Body {
    pub(super) ends: Vec<Endpoint>,
    pub(super) paths: Vec<(String, Vec<Vec<usize>>)>,
    pub(super) segments: Vec<ObjectSegment>,
    pub(super) adjustable: Option<Adjustable>,
    pub(super) piers: Vec<Pier>,
}

impl Body {
    pub(super) fn read(lines: Vec<BodyLine>, omitted: &mut Omissions) -> Result<Self, RecordError> {
        let mut body = Self::default();
        let mut lines = lines.into_iter();
        while let Some(mut line) = lines.next() {
            match line.keyword.as_str() {
                "T" | "E" | "T4" | "E4" => {
                    let end = Endpoint::read(&line.keyword, &mut line.fields)?;
                    if end.elevation == Elevation::Derived {
                        omitted.add(Omission::DerivedHeight);
                    }
                    body.ends.push(end);
                }
                "P" => body.paths.push(path(&mut line.fields)?),
                "X" => match special(&mut line.fields)? {
                    Special::Adjustable(range) => body.adjustable = Some(range),
                    Special::Piers(piers) => body.piers.extend(piers),
                    Special::Unknown => {}
                },
                "D" => {
                    if InchPoint::read(&mut line.fields)? != InchPoint::default() {
                        omitted.add(Omission::LabelPlacement);
                    }
                }
                "U" => omitted.add(Omission::DesignerInput),
                _ => body.segments.extend(ObjectSegment::read(line, &mut lines, omitted)?),
            }
        }
        Ok(body)
    }

    /// Counts the track whose colour or line width is lost.
    pub(super) fn omit_track_strokes(&self, omitted: &mut Omissions) {
        for segment in &self.segments {
            if let ObjectSegment::Track(_, stroke) = segment
                && *stroke != Stroke::default()
            {
                omitted.add(Omission::TrackAppearance);
            }
        }
    }

    pub(super) fn beziers(&self) -> Vec<[InchPoint; 4]> {
        self.segments
            .iter()
            .filter_map(|segment| match segment {
                ObjectSegment::Track(TrackSegment::Bezier(points), _) => Some(*points),
                ObjectSegment::Track(TrackSegment::Straight(..) | TrackSegment::Curve(_), _)
                | ObjectSegment::Drawing(_) => None,
            })
            .collect()
    }

    pub(super) fn into_drawing(self) -> Vec<DrawingSegment> {
        self.segments
            .into_iter()
            .filter_map(|segment| match segment {
                ObjectSegment::Drawing(segment) => Some(segment),
                ObjectSegment::Track(..) => None,
            })
            .collect()
    }
}

/// Reads `adjustable shortest longest` or `pier height "name" height "name" …`.
fn special(fields: &mut Fields) -> Result<Special, RecordError> {
    match fields.text("special kind")?.as_str() {
        "adjustable" => Ok(Special::Adjustable(Adjustable {
            shortest: fields.number("shortest length")?,
            longest: fields.number("longest length")?,
        })),
        "pier" => {
            let mut piers = Vec::new();
            while fields.remaining() > 0 {
                let height = fields.number("pier height")?;
                piers.push(Pier { height, name: fields.text("pier name")? });
            }
            Ok(Special::Piers(piers))
        }
        _ => Ok(Special::Unknown),
    }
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
