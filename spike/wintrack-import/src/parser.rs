// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::ParseError;
use crate::plan::{
    ArticleId, Definition, LAYER_COUNT, Layer, ObjectNumber, PlacedObject, Plan, Preview,
};
use crate::reader::Reader;

/// Largest file that is read; the largest known plan has 37 kB.
const MAX_FILE_SIZE: usize = 16 * 1024 * 1024;
/// Edge length of the square preview frame in pixels.
const PREVIEW_FRAME: u8 = 200;
/// Size of the preview frame in bytes, one bit per pixel.
const PREVIEW_SIZE: usize = 5000;
/// Marker before the object count.
const OBJECT_LIST_MARKER: u8 = 3;
/// Introduces the first object: new class, schema 5, class name with its 16-bit length.
const FIRST_OBJECT_TAG: &[u8] = b"\xff\xff\x05\x00\x06\x00CGleis";
/// Introduces every further object: a reference to the first class of the archive.
const NEXT_OBJECT_TAG: u16 = 0x8001;
/// Follows the last object; its high byte is the number of layers.
const LAYER_TABLE_TAG: u16 = u16::from_le_bytes([0xa0, LAYER_COUNT]);
/// Bytes of a layer's text before its name.
const LAYER_PREFIX: usize = 4;
/// Follows the last definition, as an article number.
const DEFINITIONS_END: u16 = 0;
/// Fixed number in the trailer, before the offset of the definitions.
const TRAILER_MAGIC: u32 = 12_349_876;
/// Size of the definitions' offset at the end of the file.
const TRAILER_OFFSET_SIZE: usize = 4;

impl Plan {
    /// Reads a plan file.
    ///
    /// # Errors
    ///
    /// Fails when the file is damaged, too large or of an unknown format version.
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        if bytes.len() > MAX_FILE_SIZE {
            return Err(ParseError::TooLarge {
                size: bytes.len(),
                limit: MAX_FILE_SIZE,
            });
        }
        let mut reader = Reader::new(bytes);
        let preview = parse_preview(&mut reader)?;
        let objects = parse_objects(&mut reader)?;
        let view_state = reader.array()?;
        let layers = parse_layers(&mut reader)?;
        let settings = parse_settings(&mut reader, bytes)?;
        let definitions = parse_definitions(&mut reader)?;
        parse_trailer(&mut reader)?;
        Ok(Self {
            preview,
            objects,
            view_state,
            layers,
            settings,
            definitions,
        })
    }
}

fn parse_preview(reader: &mut Reader<'_>) -> Result<Preview, ParseError> {
    let [frame, width, height] = reader.array()?;
    if frame != PREVIEW_FRAME || width > frame || height > frame {
        return Err(ParseError::UnsupportedPreview);
    }
    Ok(Preview {
        width,
        height,
        bits: reader.take(PREVIEW_SIZE)?.to_vec(),
    })
}

fn parse_objects(reader: &mut Reader<'_>) -> Result<Vec<PlacedObject>, ParseError> {
    let offset = reader.offset();
    if reader.u8()? != OBJECT_LIST_MARKER {
        return Err(ParseError::UnsupportedObjectList { offset });
    }
    let count = reader.u16()?;
    // Object numbers have to stay below both tags, which end an object's connection list.
    if count >= LAYER_TABLE_TAG {
        return Err(ParseError::TooManyObjects { count });
    }
    if count == 0 || reader.take(FIRST_OBJECT_TAG.len())? != FIRST_OBJECT_TAG {
        return Err(ParseError::UnsupportedObjectList { offset });
    }
    (1..=count)
        .map(|number| parse_object(reader, number, count))
        .collect()
}

fn parse_object(
    reader: &mut Reader<'_>,
    number: u16,
    count: u16,
) -> Result<PlacedObject, ParseError> {
    let article = ArticleId(reader.u16()?);
    let (x, y, heading) = (reader.f32()?, reader.f32()?, reader.f32()?);
    let [anchor, layer, flags, after_flags] = reader.array()?;
    let (height, far_height_or_grade) = (reader.i16()?, reader.i16()?);
    let undecoded = (after_flags, reader.array()?);

    let end_tag = if number == count {
        LAYER_TABLE_TAG
    } else {
        NEXT_OBJECT_TAG
    };
    let mut connections = Vec::new();
    loop {
        let connection = reader.u16()?;
        if connection == end_tag {
            break;
        }
        if connection > count {
            return Err(ParseError::InvalidReference { object: number });
        }
        connections.push(ObjectNumber::new(connection));
    }

    let has_valid_anchor = usize::from(anchor) < connections.len().max(1);
    if !has_valid_anchor || layer >= LAYER_COUNT {
        return Err(ParseError::InvalidReference { object: number });
    }
    Ok(PlacedObject {
        article,
        x,
        y,
        heading,
        anchor,
        layer,
        flags,
        height,
        far_height_or_grade,
        undecoded,
        connections,
    })
}

fn parse_layers(reader: &mut Reader<'_>) -> Result<Vec<Layer>, ParseError> {
    (0..LAYER_COUNT).map(|_| parse_layer(reader)).collect()
}

fn parse_layer(reader: &mut Reader<'_>) -> Result<Layer, ParseError> {
    let offset = reader.offset();
    let visible = match reader.u8()? {
        0 => false,
        1 => true,
        _ => return Err(ParseError::InvalidLayer { offset }),
    };
    let length = usize::from(reader.u8()?);
    let name_length = length
        .checked_sub(LAYER_PREFIX)
        .ok_or(ParseError::InvalidLayer { offset })?;
    let undecoded = reader.array()?;
    let name = crate::cp1252::decode(reader.take(name_length)?);
    Ok(Layer {
        visible,
        undecoded,
        name,
    })
}

/// Reads the bytes between the layers and the definitions, whose offset ends the file.
fn parse_settings(reader: &mut Reader<'_>, bytes: &[u8]) -> Result<Vec<u8>, ParseError> {
    let offset = bytes.len().saturating_sub(TRAILER_OFFSET_SIZE);
    let unsupported = ParseError::UnsupportedTrailer { offset };
    let trailer = bytes.last_chunk().ok_or(unsupported)?;
    let definitions = usize::try_from(u32::from_le_bytes(*trailer)).ok();
    let length = definitions.and_then(|start| start.checked_sub(reader.offset()));
    reader.take(length.ok_or(unsupported)?).map(<[u8]>::to_vec)
}

fn parse_definitions(reader: &mut Reader<'_>) -> Result<Vec<Definition>, ParseError> {
    let mut definitions = Vec::new();
    loop {
        let article = reader.u16()?;
        if article == DEFINITIONS_END {
            return Ok(definitions);
        }
        definitions.push(Definition {
            article: ArticleId(article),
            name: reader.text()?,
            article_number: reader.text()?,
            undecoded_name: reader.text()?,
            undecoded_kind: reader.array()?,
            undecoded_before_length: reader.f32()?,
            track_length: reader.f32()?,
            undecoded_after_length: reader.f32()?,
            description: reader.text()?,
            drawing: reader.text()?,
            endpoint_count: reader.u8()?,
        });
    }
}

fn parse_trailer(reader: &mut Reader<'_>) -> Result<(), ParseError> {
    let offset = reader.offset();
    let magic = reader.u32()?;
    reader.take(TRAILER_OFFSET_SIZE)?;
    if magic == TRAILER_MAGIC && reader.is_at_end() {
        Ok(())
    } else {
        Err(ParseError::UnsupportedTrailer { offset })
    }
}
