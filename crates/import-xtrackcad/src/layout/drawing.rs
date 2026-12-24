// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A drawing of a layout file, which holds several lines, areas and texts.

use spwk_geometry::api::Placement;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Angle;
use spwk_track::api::LineType;
use spwk_track::api::NewDrawing;

use super::layer_line;
use super::record::Record;
use super::segment;
use super::segment::Segment;
use crate::track_body;
use crate::words::Words;

/// The keywords of drawings.
pub(super) const KEYWORDS: [&str; 4] = ["DRAW", "BZRLIN", "TABLEEDGE", "TEXT"];
/// The bits of the options that tell the pattern of the lines.
const PATTERN: i64 = 0b111;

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
        let mut words = record.head;
        let _number = words.index()?;
        let mut read = Self {
            layer: words.index()?,
            is_damaged: !record.is_whole,
            ..Self::default()
        };
        let mut options = words.flags()?;
        match record.keyword {
            "DRAW" => {
                let line = pattern(options)?;
                options &= !PATTERN;
                read.segments(&mut words, &record.body, line)?;
            }
            "TEXT" => {
                let colour = layer_line::colour(words.index()?);
                let _width = words.number()?;
                read.add(segment::single_text(&mut words, colour)?);
            }
            keyword => {
                let look = segment::look(&mut words, LineType::Solid)?;
                read.add(if keyword == "BZRLIN" {
                    let _scale = words.word()?;
                    let _visibility = words.word()?;
                    segment::bezier(&mut words, look)?
                } else {
                    segment::meaningful_line(&mut words, look, false)?
                });
            }
        }
        if options != 0 {
            read.left_out.push(LeftOut::View);
        }
        Some(read)
    }

    /// Reads `colour width x y [height] angle` and the segments, which lie about that origin.
    fn segments(&mut self, words: &mut Words<'_>, body: &[&str], line: LineType) -> Option<()> {
        // Every segment has a colour and a width of its own.
        let _colour = words.word()?;
        let _width = words.word()?;
        let [x, y, mut clockwise] = words.numbers()?;
        if !words.rest().is_empty() {
            clockwise = words.number()?;
        }
        let turn = Angle::from_degrees(-clockwise);
        let placement = Placement::new(track_body::point(x, y), turn);
        let mut lines = body;
        while let Some((first, following)) = lines.split_first() {
            lines = following;
            if segment::is_corner(first) {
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

/// The pattern that the lowest bits of the options tell.
const fn pattern(options: i64) -> Option<LineType> {
    Some(match options & PATTERN {
        0 => LineType::Solid,
        1 => LineType::Dashed,
        2 => LineType::Dotted,
        3 => LineType::DashDot,
        4 => LineType::DashDotDot,
        5 => LineType::Centre,
        6 => LineType::Phantom,
        _ => return None,
    })
}
