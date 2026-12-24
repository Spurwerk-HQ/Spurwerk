// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::ops::RangeInclusive;

use crate::error::{ImportError, RecordError, RecordProblem};
use crate::limits::Limits;
use crate::omission::{Omission, Omissions};
use crate::style::Colour;
use crate::text::Fields;

use super::object::Object;
use super::record::{self, BodyForm, Lines, Record};
use super::segment;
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
    /// Whether it is a module.
    pub is_module: bool,
    /// The colour of its objects; `None` where the layer does not use it.
    pub colour: Option<Colour>,
    /// The numbers of the layers that are shown and hidden with it.
    pub linked: Vec<u32>,
    /// Its own settings; `None` where those of the layout hold.
    pub settings: Option<LayerSettings>,
}

/// The settings of a layer that differ from those of the layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerSettings {
    /// The smallest radius in inches; 0 for none.
    pub smallest_radius: f64,
    /// The largest grade in percent; 0 for none.
    pub largest_grade: f64,
    /// The length of a sleeper in inches.
    pub sleeper_length: f64,
    /// The width of a sleeper in inches.
    pub sleeper_width: f64,
    /// The spacing of the sleepers in inches.
    pub sleeper_spacing: f64,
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
    /// What the reader left out of the file header.
    pub omitted: Omissions,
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
            let keyword = record::keyword(&line.1);
            let form = if keyword == "NOTE" && has_unquoted_notes {
                BodyForm::Prose
            } else {
                BodyForm::Indented
            };
            let vehicle_note = if keyword == "CAR" && has_unquoted_notes {
                record::vehicle_note(&mut lines)
            } else {
                String::new()
            };
            let record = Record::read(&line, &mut lines, form, limits)?.map(|mut record| {
                record.prose.push_str(&vehicle_note);
                record
            });
            match record.and_then(Object::from_record) {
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
            "MAPSCALE" => self.omitted.add(Omission::MapScale),
            "SCALE" => rest.trim().clone_into(&mut self.scale),
            "ROOMSIZE" => {
                let mut fields = Fields::split(rest, *number)?;
                let width = fields.number("width")?;
                fields.skip(1);
                self.room = Some(InchPoint { x: width, y: fields.number("depth")? });
            }
            "LAYERS" => {
                self.read_layer(&mut Fields::split(rest, *number)?)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Reads a layer or one of the records `CURRENT`, `LINK` and `SET` about a layer.
    fn read_layer(&mut self, fields: &mut Fields) -> Result<(), RecordError> {
        match fields.text("layer")?.as_str() {
            "CURRENT" => self.omitted.add(Omission::ActiveLayer),
            "LINK" => {
                let number = fields.index("layer")?;
                let linked = linked_layers(&fields.text("linked layers")?);
                match self.layers.iter_mut().find(|layer| layer.number == number) {
                    Some(layer) => layer.linked.extend(linked),
                    None => self.omitted.add(Omission::LayerSetting),
                }
            }
            "SET" => self.omitted.add(Omission::LayerSetting),
            number => {
                let number =
                    number.parse().ok().ok_or(fields.error(RecordProblem::Number("layer")))?;
                let layer = layer(number, fields, &mut self.omitted)?;
                self.layers.push(layer);
            }
        }
        Ok(())
    }
}

/// Reads the numbers in a list such as `2;5`, which count the layers from 1.
fn linked_layers(list: &str) -> Vec<u32> {
    list.split(';').filter_map(|number| number.trim().parse::<u32>().ok()?.checked_sub(1)).collect()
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

/// Reads `visible frozen on-map colour module colour-unused colour-flags button-off "name"` and,
/// since version 12, further settings.
fn layer(number: u32, fields: &mut Fields, omitted: &mut Omissions) -> Result<Layer, RecordError> {
    let is_visible = fields.whole("visible")? != 0;
    let is_frozen = fields.whole("frozen")? != 0;
    if fields.whole("on map")? == 0 {
        omitted.add(Omission::LayerOffMap);
    }
    let colour = segment::colour(fields)?;
    let is_module = fields.whole("module")? != 0;
    let is_colour_used = fields.whole("colour unused")? == 0;
    let has_colour_flags = fields.whole("colour flags")? != 0;
    let is_button_off = fields.whole("button off")? != 0;
    let name = fields.text("layer name")?;
    let settings = layer_settings(fields)?;
    if has_colour_flags || is_button_off || settings.is_some() {
        omitted.add(Omission::LayerSetting);
    }
    Ok(Layer {
        number,
        name,
        is_visible,
        is_frozen,
        is_module,
        colour: is_colour_used.then_some(colour),
        linked: Vec::new(),
        settings,
    })
}

/// Reads `inherit scale-index radius grade sleeper-length sleeper-width sleeper-spacing`, which files
/// of version 5.3 of the program have.
///
/// The scale is left out, because no document says which scale a number means.
fn layer_settings(fields: &mut Fields) -> Result<Option<LayerSettings>, RecordError> {
    if fields.remaining() == 0 || fields.whole("inherit")? != 0 {
        return Ok(None);
    }
    fields.skip(1);
    Ok(Some(LayerSettings {
        smallest_radius: fields.number("smallest radius")?,
        largest_grade: fields.number("largest grade")?,
        sleeper_length: fields.number("sleeper length")?,
        sleeper_width: fields.number("sleeper width")?,
        sleeper_spacing: fields.number("sleeper spacing")?,
    }))
}
