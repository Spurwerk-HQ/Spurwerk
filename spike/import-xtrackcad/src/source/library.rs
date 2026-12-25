// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::{ImportError, RecordError};
use crate::limits::Limits;
use crate::omission::Omissions;
use crate::text::Fields;

use super::body::{Adjustable, Body, Pier};
use super::endpoint::Endpoint;
use super::object::{Compound, Title};
use super::record::{self, BodyForm, Record};
use super::shape::InchPoint;
use super::vehicle::VehicleRecord;

/// The keywords that start a record of a parameter file. Only they end a body that is not closed,
/// because some files do not indent their bodies.
const RECORD_KEYWORDS: &[&str] =
    &["CONTENTS", "SUBCONTENTS", "TURNOUT", "STRUCTURE", "CARPART", "CARPROTO"];

/// What an entry of a parameter file describes.
#[derive(Clone, Debug, PartialEq)]
pub enum LibraryContent {
    /// Sectional track, a turnout or a crossing.
    Track {
        /// The segments and paths; their origin is that of the article.
        compound: Compound,
        /// The ends.
        ends: Vec<Endpoint>,
        /// The lengths of an adjustable piece.
        adjustable: Option<Adjustable>,
    },
    /// A building or another article without track.
    Structure {
        /// The segments; their origin is that of the article.
        compound: Compound,
        /// The heights in which a pier is made.
        piers: Vec<Pier>,
    },
    /// A vehicle.
    Vehicle(VehicleRecord),
    /// A record this importer does not take over, by its keyword.
    Other(String),
}

/// An entry of a parameter file.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryItem {
    /// The line where it starts, counted from 1.
    pub line: usize,
    /// The name of its scale; `None` for an article that fits every scale.
    pub scale: Option<String>,
    /// The heading (`SUBCONTENTS` or `CONTENTS`) it stands under.
    pub heading: String,
    /// What it is.
    pub content: LibraryContent,
    /// What the reader left out.
    pub omitted: Omissions,
}

/// A parameter file (`.xtp`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    /// The first `CONTENTS` record.
    pub name: String,
    /// The entries in the order of the file.
    pub items: Vec<LibraryItem>,
    /// The entries that could not be read.
    pub damaged: Vec<RecordError>,
}

impl Library {
    /// Reads a parameter file.
    ///
    /// # Errors
    ///
    /// Fails when the file does not start with a `CONTENTS` record or exceeds a limit.
    pub fn parse(bytes: &[u8], limits: &Limits) -> Result<Self, ImportError> {
        let mut lines = record::numbered_lines(bytes, limits)?;
        let mut library = Self::default();
        let mut heading = None;
        while let Some(line) = lines.next() {
            if record::is_passed_over(&line.1) {
                continue;
            }
            let (keyword, rest) = record::split_keyword(&line.1);
            let is_heading = matches!(keyword, "CONTENTS" | "SUBCONTENTS");
            if heading.is_none() {
                if keyword != "CONTENTS" {
                    return Err(ImportError::NotALibrary);
                }
                rest.trim().clone_into(&mut library.name);
            }
            if is_heading {
                heading = Some(rest.trim().to_owned());
                continue;
            }
            if library.items.len() + library.damaged.len() >= limits.objects {
                return Err(ImportError::LimitExceeded("objects"));
            }
            let form = BodyForm::UpTo(RECORD_KEYWORDS);
            let heading = heading.as_deref().unwrap_or_default();
            match Record::read(&line, &mut lines, form, limits)?
                .and_then(|record| LibraryItem::from_record(record, heading))
            {
                Ok(item) => library.items.push(item),
                Err(damage) => library.damaged.push(damage),
            }
        }
        Ok(library)
    }
}

impl LibraryItem {
    fn from_record(record: Record, heading: &str) -> Result<Self, RecordError> {
        let Record { keyword, mut fields, body, .. } = record;
        let line = fields.line();
        let mut omitted = Omissions::default();
        let (scale, content) = match keyword.as_str() {
            "TURNOUT" => {
                let (scale, title) = scale_and_title(&mut fields)?;
                let mut body = Body::read(body, &mut omitted)?;
                body.omit_track_strokes(&mut omitted);
                let ends = std::mem::take(&mut body.ends);
                let adjustable = body.adjustable;
                let compound = compound(&title, body);
                (scale, LibraryContent::Track { compound, ends, adjustable })
            }
            "STRUCTURE" => {
                let (scale, title) = scale_and_title(&mut fields)?;
                let mut body = Body::read(body, &mut omitted)?;
                let piers = std::mem::take(&mut body.piers);
                (scale, LibraryContent::Structure { compound: compound(&title, body), piers })
            }
            "CARPART" => {
                let (scale, title) = scale_and_title(&mut fields)?;
                let vehicle = VehicleRecord::read(&title, &mut fields, &mut omitted)?;
                (scale, LibraryContent::Vehicle(vehicle))
            }
            _ => (None, LibraryContent::Other(keyword)),
        };
        Ok(Self { line, scale, heading: heading.to_owned(), content, omitted })
    }
}

fn scale_and_title(fields: &mut Fields) -> Result<(Option<String>, String), RecordError> {
    const ANY_SCALE: &str = "*";
    let scale = fields.text("scale")?;
    Ok(((scale != ANY_SCALE).then_some(scale), fields.text("title")?))
}

fn compound(title: &str, body: Body) -> Compound {
    Compound {
        title: Title::parse(title),
        origin: InchPoint::default(),
        rotation_deg: 0.0,
        paths: body.paths,
        segments: body.segments,
    }
}
