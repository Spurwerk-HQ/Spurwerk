// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a plan file from its first byte to its last.

use std::collections::BTreeMap;

use glam::DVec2;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportError;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::windows_1252;

use crate::byte_reader::ByteReader;
use crate::plan::ArticleNumber;
use crate::plan::OwnArticle;
use crate::plan::PlacedObject;
use crate::plan::Plan;
use crate::plan::PlanLayer;

/// The only format version that was checked with real plans.
const VERSION: &str = "7.1";
/// The most characters of a version.
const LONGEST_VERSION: usize = 16;
/// The width of the frame of the small picture at the beginning, in pixels.
const PICTURE_FRAME: u8 = 200;
/// The bytes of that picture, one bit for each pixel.
const PICTURE_SIZE: usize = 5000;
/// Stands before the number of objects.
const OBJECTS: u8 = 3;
/// Stands before the first object: a new class with its schema, its length and its name.
const FIRST_OBJECT: &[u8] = b"\xff\xff\x05\x00\x06\x00CGleis";
/// Stands before every other object.
const NEXT_OBJECT: u16 = 0x8001;
/// The number of layers of every plan.
const LAYERS: u8 = 99;
/// Follows the last object.
const OBJECTS_END: u16 = u16::from_le_bytes([0xa0, LAYERS]);
/// The bytes about the view behind the objects.
const VIEW_SIZE: usize = 5;
/// The bytes of a layer before its name that are not understood.
const LAYER_BYTES: usize = 4;
/// The bytes between the layers and the plan's own articles.
const SETTINGS_SIZE: usize = 2320;
/// Where the version stands in these bytes.
const VERSION_PLACE: usize = 10;
/// The bytes of an object behind its heights that are not understood.
const OBJECT_BYTES: usize = 14;
/// The flag of hidden track.
const HIDDEN: u8 = 1;
/// The most ends of a piece; a turntable has one for every place where a track can begin.
const MOST_ENDS: usize = 200;
/// Stands in place of the number of another own article.
const OWN_ARTICLES_END: u16 = 0;
/// The number behind the own articles.
const TRAILER: u32 = 12_349_876;

/// Reads a plan.
pub(crate) fn read(file: &[u8]) -> Result<Plan, ImportError> {
    let mut reader = ByteReader::new(file);
    let is_picture = reader.array().is_some_and(|[frame, width, height]| {
        frame == PICTURE_FRAME && width <= frame && height <= frame
    });
    if !is_picture {
        return Err(ImportError::OtherKind);
    }
    let own_articles = own_articles_place(file).ok_or(ImportError::Damaged)?;
    let (objects, layers) = objects_and_layers(&mut reader).ok_or_else(|| {
        // Another version can differ before the place where the version stands.
        let settings = own_articles.checked_sub(SETTINGS_SIZE);
        let version = settings.and_then(|settings| version(file.get(settings..)?));
        version.map_or(ImportError::Damaged, other_version)
    })?;
    let settings = file.get(reader.place()..own_articles);
    let version = settings.and_then(version).ok_or(ImportError::Damaged)?;
    if version != VERSION {
        return Err(ImportError::OtherVersion(version));
    }
    let own_articles = file.get(own_articles..).and_then(own_articles_and_trailer);
    Ok(Plan {
        objects,
        layers,
        own_articles: own_articles.ok_or(ImportError::Damaged)?,
    })
}

/// The error for a file of this version that cannot be read.
fn other_version(version: String) -> ImportError {
    if version == VERSION {
        ImportError::Damaged
    } else {
        ImportError::OtherVersion(version)
    }
}

/// Where the own articles of the plan begin, which the last bytes of the file say.
fn own_articles_place(file: &[u8]) -> Option<usize> {
    let place = u32::from_le_bytes(*file.last_chunk()?);
    usize::try_from(place).ok()
}

/// The version that stands in the settings.
fn version(settings: &[u8]) -> Option<String> {
    let (length, text) = settings.get(VERSION_PLACE..)?.split_first()?;
    let version = windows_1252(text.get(..usize::from(*length))?);
    let is_version = !version.is_empty()
        && version.len() <= LONGEST_VERSION
        && version
            .chars()
            .all(|letter| letter.is_ascii_digit() || letter == '.');
    is_version.then_some(version)
}

fn objects_and_layers(reader: &mut ByteReader<'_>) -> Option<(Vec<PlacedObject>, Vec<PlanLayer>)> {
    reader.bytes(PICTURE_SIZE)?;
    if reader.u8()? != OBJECTS {
        return None;
    }
    let count = reader.u16()?;
    // The number of an object has to differ from what ends the list of its neighbours.
    if count == 0 || count >= OBJECTS_END || reader.bytes(FIRST_OBJECT.len())? != FIRST_OBJECT {
        return None;
    }
    let objects = (1..=count).map(|number| {
        let end = if number == count {
            OBJECTS_END
        } else {
            NEXT_OBJECT
        };
        object(reader, count, end)
    });
    let objects: Option<Vec<_>> = objects.collect();
    let objects = objects?;
    reader.bytes(VIEW_SIZE)?;
    let layers: Option<Vec<_>> = (0..LAYERS).map(|_| layer(reader)).collect();
    Some((objects, layers?))
}

/// Reads one of `count` objects and the number `end` behind it.
fn object(reader: &mut ByteReader<'_>, count: u16, end: u16) -> Option<PlacedObject> {
    let article = ArticleNumber(reader.u16()?);
    let position = DVec2::new(reader.f32()?, reader.f32()?);
    let anchor = Pose::new(position, Angle::from_radians(reader.f32()?).normalised());
    let [anchor_end, layer, flags, _] = reader.array()?;
    // The second number is a height or a grade, and either lifts an end.
    let has_height = [reader.i16()?, reader.i16()?] != [0, 0];
    reader.bytes(OBJECT_BYTES)?;
    let mut neighbours = Vec::new();
    loop {
        let neighbour = reader.u16()?;
        if neighbour == end {
            break;
        }
        if neighbour > count || neighbours.len() == MOST_ENDS {
            return None;
        }
        neighbours.push(neighbour.checked_sub(1).map(usize::from));
    }
    let anchor_end = usize::from(anchor_end);
    let is_known_end = anchor_end < neighbours.len().max(1);
    (is_known_end && layer < LAYERS).then_some(PlacedObject {
        article,
        anchor,
        anchor_end,
        layer: layer.into(),
        is_hidden: flags & HIDDEN != 0,
        has_height,
        neighbours,
    })
}

fn layer(reader: &mut ByteReader<'_>) -> Option<PlanLayer> {
    let is_visible = match reader.u8()? {
        0 => false,
        1 => true,
        _ => return None,
    };
    let length = usize::from(reader.u8()?).checked_sub(LAYER_BYTES)?;
    reader.bytes(LAYER_BYTES)?;
    let name = windows_1252(reader.bytes(length)?);
    Some(PlanLayer { name, is_visible })
}

/// Reads the rest of the file.
fn own_articles_and_trailer(rest: &[u8]) -> Option<BTreeMap<ArticleNumber, OwnArticle>> {
    let mut reader = ByteReader::new(rest);
    let mut articles = BTreeMap::new();
    loop {
        let number = reader.u16()?;
        if number == OWN_ARTICLES_END {
            break;
        }
        let article = own_article(&mut reader)?;
        articles.entry(ArticleNumber(number)).or_insert(article);
    }
    let is_trailer = reader.u32()? == TRAILER;
    let _own_place = reader.u32()?;
    (is_trailer && reader.is_at_end()).then_some(articles)
}

fn own_article(reader: &mut ByteReader<'_>) -> Option<OwnArticle> {
    let (name, number, _) = (reader.text()?, reader.text()?, reader.text()?);
    let _kind: [u8; 2] = reader.array()?;
    let _measures = [reader.f32()?, reader.f32()?, reader.f32()?];
    let _description = reader.text()?;
    let drawing = reader.text()?;
    let _ends = reader.u8()?;
    Some(OwnArticle {
        name,
        number,
        drawing,
    })
}
