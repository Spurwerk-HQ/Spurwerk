// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A drawing of a layout file, which holds several lines, areas and texts.

use spwk_ports_interchange::api::LeftOut;
use spwk_track::api::LineType;
use spwk_track::api::NewDrawing;

use super::origin::origin;
use super::record::Record;
use super::segment;
use super::segment::Segment;
use crate::track_body;
use crate::track_body::APPROXIMATION;
use crate::words::Words;

/// The keywords of drawings.
pub(super) const KEYWORDS: [&str; 4] = ["DRAW", "BZRLIN", "TABLEEDGE", TEXT];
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
            "DRAW" => read.segments(&mut words, record)?,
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
                let look = segment::plain_look(LineType::Solid);
                let edge = segment::meaningful_line(&mut words, look, version.has_heights())?;
                read.add(edge);
            }
        }
        Some(read)
    }

    /// Reads the pattern, two numbers without a meaning, `x y [height] angle` and the segments,
    /// which lie about that origin.
    fn segments(&mut self, words: &mut Words<'_>, record: &Record<'_>) -> Option<()> {
        let version = record.version;
        let line = if version.has_heights() {
            segment::pattern(words.index()?)?
        } else {
            LineType::Solid
        };
        if version.has_layers() {
            let _unused: [f64; 2] = words.numbers()?;
        }
        let placement = origin(words, version)?;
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
        if self.drawings.len() > 1 {
            self.left_out.push(LeftOut::DrawingGroups);
        }
        Some(())
    }

    fn add(&mut self, segment: Segment) {
        self.drawings.extend(segment.drawing);
        self.left_out.extend(segment.left_out);
    }
}
