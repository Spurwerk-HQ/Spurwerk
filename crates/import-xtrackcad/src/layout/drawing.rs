// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A drawing or a building of a layout file, which holds several lines, areas and texts.

use std::sync::Arc;

use spwk_geometry::api::Placement;
use spwk_ports_interchange::api::LeftOut;
use spwk_track::api::DrawingLook;
use spwk_track::api::DrawingShape;
use spwk_track::api::Group;
use spwk_track::api::ImportedAs;
use spwk_track::api::LineType;
use spwk_track::api::NewDrawing;
use spwk_track::api::Purpose;

use super::origin::origin;
use super::record::Record;
use super::segment;
use super::segment::Segment;
use super::track_object::labelled;
use crate::title::Title;
use crate::track_body;
use crate::track_body::APPROXIMATION;
use crate::words::Words;

/// The keywords of drawings.
pub(super) const KEYWORDS: [&str; 5] = ["DRAW", STRUCTURE, "BZRLIN", "TABLEEDGE", TEXT];
const STRUCTURE: &str = "STRUCTURE";
/// How many numbers `x y angle` are.
const PLACE_AND_ANGLE: usize = 3;
const TEXT: &str = "TEXT";

/// What a record draws.
#[derive(Debug, Default)]
pub(super) struct DrawingRecord {
    /// The number of its layer in the file.
    pub(super) layer: u32,
    /// Everything that can be seen, the lowest first.
    pub(super) drawings: Vec<NewDrawing>,
    pub(super) left_out: Vec<LeftOut>,
    /// Whether a part of it cannot be read and is left out.
    pub(super) is_damaged: bool,
}

impl DrawingRecord {
    /// Reads a record with one of the [`KEYWORDS`]; `None` if nothing of it can be read.
    pub(super) fn read(record: &Record<'_>) -> Option<Self> {
        let version = record.version;
        let mut words = record.head;
        if version.has_layers() || record.keyword != TEXT {
            let _number = words.index()?;
        }
        let layer = if version.has_layers() {
            words.index()?
        } else {
            0
        };
        let mut read = Self {
            layer,
            is_damaged: !record.is_whole,
            ..Self::default()
        };
        match record.keyword {
            "DRAW" => read.drawing(&mut words, record)?,
            STRUCTURE => read.building(&mut words, record)?,
            "BZRLIN" => {
                if words.flags()? != 0 {
                    read.left_out.push(LeftOut::View);
                }
                read.add(segment::single_bezier(&mut words)?);
            }
            TEXT => read.add(segment::single_text(&mut words, version)?),
            _ => {
                if version.has_layers() {
                    let _unused: [f64; 3] = words.numbers()?;
                }
                let look = DrawingLook::default();
                let edge = segment::table_edge(&mut words, look, version.has_heights())?;
                read.add(edge);
            }
        }
        Some(read)
    }

    /// Reads the pattern, numbers without a meaning, `x y [height] angle` and the segments, which lie
    /// about that origin. Old files have two or three such numbers and no pattern.
    fn drawing(&mut self, words: &mut Words<'_>, record: &Record<'_>) -> Option<()> {
        let version = record.version;
        let line = if version.has_heights() {
            segment::pattern(words.index()?)?
        } else {
            LineType::Solid
        };
        if version.has_heights() {
            let _unused: [f64; 2] = words.numbers()?;
        } else {
            let mut ahead = *words;
            let count = std::iter::from_fn(|| ahead.number()).count();
            for _ in PLACE_AND_ANGLE..count {
                let _unused = words.number()?;
            }
        }
        let placement = origin(words, version)?;
        self.segments(record, line, placement);
        if self.drawings.len() > 1 {
            self.unite(None, Purpose::Sketch);
        }
        Some(())
    }

    /// Reads `[options 0 pattern] scale visibility x y [height] angle "title"` and the segments,
    /// which lie about that origin. The oldest layers have two numbers without a meaning there.
    fn building(&mut self, words: &mut Words<'_>, record: &Record<'_>) -> Option<()> {
        let version = record.version;
        let mut line = LineType::Solid;
        if version.has_options_of_buildings() {
            let options = words.index()?;
            self.left_out
                .extend((options != 0).then_some(LeftOut::View));
            let _position = words.number()?;
            line = segment::pattern(words.index()?)?;
        } else if version.has_layers() {
            let _unused: [f64; 2] = words.numbers()?;
        }
        let _scale = words.word()?;
        let _visibility = words.flags()?;
        let placement = origin(words, version)?;
        let title = labelled(Title::new(&words.escaped_text()?));
        self.segments(record, line, placement);
        self.unite(title.as_ref(), Purpose::Building);
        Some(())
    }

    fn segments(&mut self, record: &Record<'_>, line: LineType, placement: Placement) {
        let mut lines = record.body.as_slice();
        let mut is_approximation = false;
        while let Some((first, following)) = lines.split_first() {
            lines = following;
            if APPROXIMATION.contains(&first.trim()) {
                is_approximation = !is_approximation;
                continue;
            }
            if is_approximation || track_body::is_corner(first) {
                continue;
            }
            match segment::read(first, following, line) {
                Some(segment) => self.add(segment),
                None => self.is_damaged = true,
            }
        }
        for drawing in &mut self.drawings {
            drawing.shape = drawing.shape.clone().placed(placement);
        }
        // Far from the origin the ends of a very short line round to one point.
        let read = self.drawings.len();
        self.drawings.retain(NewDrawing::is_valid);
        let unseen = read - self.drawings.len();
        self.left_out
            .extend(std::iter::repeat_n(LeftOut::Drawings, unseen));
    }

    /// Makes the drawings one object, or as few as can hold them.
    fn unite(&mut self, title: Option<&Arc<ImportedAs>>, purpose: Purpose) {
        let groups = self.drawings.chunks(Group::MOST_FIGURES).map(|figures| {
            let group = Group {
                figures: figures.to_vec(),
                imported_as: title.cloned(),
            };
            NewDrawing {
                purpose,
                ..DrawingShape::Group(group).into()
            }
        });
        self.drawings = groups.collect();
    }
    fn add(&mut self, segment: Segment) {
        self.drawings.extend(segment.drawing);
        self.left_out.extend(segment.left_out);
    }
}
