// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::ops::RangeInclusive;

use crate::error::{ImportError, RecordError};
use crate::limits::Limits;
use crate::text::Fields;

use super::object::Object;
use super::record::{self, BodyForm, Lines, Record};
use super::shape::InchPoint;

/// The format versions that were checked against files.
const SUPPORTED_VERSIONS: RangeInclusive<u32> = 7..=12;
/// The first version that keeps the text of a note in its record.
const FIRST_VERSION_WITH_QUOTED_NOTES: u32 = 12;

/// A layer of the layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// The number by which objects name it.
    pub number: u32,
    /// The name the user gave it, or an empty text.
    pub name: String,
    /// Whether it is shown.
    pub is_visible: bool,
    /// Whether it is protected against changes.
    pub is_frozen: bool,
}

/// A layout file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// The format version.
    pub version: u32,
    /// The two title lines.
    pub titles: [String; 2],
    /// Width and depth of the room.
    pub room: Option<InchPoint>,
    /// The name of the scale.
    pub scale: String,
    /// The layers the file defines.
    pub layers: Vec<Layer>,
    /// The objects in the order of the file.
    pub objects: Vec<Object>,
    /// The objects that could not be read.
    pub damaged: Vec<RecordError>,
    /// Whether the closing record of the file is there.
    pub is_complete: bool,
}

impl Layout {
    /// Reads a layout file.
    ///
    /// # Errors
    ///
    /// Fails when the file is no layout of a supported version, its header is damaged or it exceeds
    /// a limit.
    pub fn parse(bytes: &[u8], limits: &Limits) -> Result<Self, ImportError> {
        let mut lines = record::numbered_lines(bytes, limits)?;
        let version = version(&mut lines)?;
        let mut layout = Self { version, ..Self::default() };
        while let Some(line) = lines.next() {
            if record::is_end(&line.1) {
                layout.is_complete = true;
                break;
            }
            if record::is_passed_over(&line.1) || layout.read_header(&line)? {
                continue;
            }
            if layout.objects.len() + layout.damaged.len() >= limits.objects {
                return Err(ImportError::LimitExceeded("objects"));
            }
            let has_unquoted_notes = version < FIRST_VERSION_WITH_QUOTED_NOTES;
            let form = match record::keyword(&line.1) {
                "NOTE" if has_unquoted_notes => BodyForm::Prose,
                "CAR" if has_unquoted_notes => {
                    record::skip_vehicle_note(&mut lines);
                    BodyForm::Indented
                }
                _ => BodyForm::Indented,
            };
            match Record::read(&line, &mut lines, form, limits)?.and_then(Object::from_record) {
                Ok(object) => layout.objects.push(object),
                Err(damage) => layout.damaged.push(damage),
            }
        }
        Ok(layout)
    }

    /// Reads a record of the file header; returns `false` for a record that is an object.
    fn read_header(&mut self, (number, line): &(usize, String)) -> Result<bool, RecordError> {
        let (keyword, rest) = record::split_keyword(line);
        let [first_title, second_title] = &mut self.titles;
        match keyword {
            "TITLE1" => rest.trim().clone_into(first_title),
            "TITLE2" => rest.trim().clone_into(second_title),
            "MAPSCALE" => {}
            "SCALE" => rest.trim().clone_into(&mut self.scale),
            "ROOMSIZE" => {
                let mut fields = Fields::split(rest, *number)?;
                let width = fields.number("width")?;
                fields.skip(1);
                self.room = Some(InchPoint { x: width, y: fields.number("depth")? });
            }
            "LAYERS" => {
                if rest.starts_with(|first: char| first.is_ascii_digit()) {
                    self.layers.push(layer(&mut Fields::split(rest, *number)?)?);
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

fn version(lines: &mut Lines<'_>) -> Result<u32, ImportError> {
    let version = lines
        .find(|(_, line)| !record::is_passed_over(line))
        .and_then(|(_, line)| {
            line.strip_prefix("VERSION ")?.split_whitespace().next()?.parse().ok()
        })
        .ok_or(ImportError::NotALayout)?;
    if SUPPORTED_VERSIONS.contains(&version) {
        Ok(version)
    } else {
        Err(ImportError::UnsupportedVersion(version))
    }
}

/// Reads `number visible frozen on-map colour module 0 0 0 "name"`.
fn layer(fields: &mut Fields) -> Result<Layer, RecordError> {
    let number = fields.index("layer")?;
    let is_visible = fields.whole("visible")? != 0;
    let is_frozen = fields.whole("frozen")? != 0;
    fields.skip(6);
    Ok(Layer { number, name: fields.text("layer name")?, is_visible, is_frozen })
}
