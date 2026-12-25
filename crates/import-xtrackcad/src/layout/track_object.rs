// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A track object of a layout file.

use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::ImportedAs;

use super::origin::origin;
use super::plain_track;
use super::record::Record;
use crate::format_version::FormatVersion;
use crate::importer::TOOL;
use crate::scales;
use crate::segment_kind::SegmentKind;
use crate::shape;
use crate::title::Title;
use crate::track_body;
use crate::track_body::Part;
use crate::track_body::TrackBody;
use crate::words::Words;

/// The keywords of track.
pub(super) const KEYWORDS: [&str; 7] = [
    "STRAIGHT",
    "CURVE",
    "JOINT",
    "BEZIER",
    "CORNU",
    TURNOUT,
    "TURNTABLE",
];
const TURNOUT: &str = "TURNOUT";
/// The most ends of a piece, one for every degree of a turntable.
const MOST_ENDS: usize = 360;
/// The bits of the options that tell the width of the rails; the others tell how XTrackCAD shows and
/// edits the piece.
const RAIL_WIDTH: i64 = 0b11;
/// The bit of the options of an end that tells about a gap, which old files keep in the second byte.
const GAP: i64 = 1;
const OLD_GAP: i64 = GAP << 8;
/// What the lowest bits of the height of an end say when it has none.
const NO_HEIGHT: i64 = 0;
const HEIGHT_KIND: i64 = 0b111;
/// The visibility of track without anything special; the oldest files write the first.
const PLAIN_LOOKS: [i64; 2] = [-1, 2];

/// A piece of track.
#[derive(Clone, Debug)]
pub(super) struct TrackObject {
    pub(super) line: usize,
    /// The number by which other objects name it.
    pub(super) number: u32,
    /// The number of its layer in the file.
    pub(super) layer: u32,
    pub(super) scale: Option<Scale>,
    pub(super) label: Option<Arc<ImportedAs>>,
    pub(super) shape: ImportedShape,
    /// What each end joins.
    pub(super) joining: Vec<Joining>,
    /// Whether the ways in the file do not lead to the ends.
    pub(super) has_broken_ways: bool,
    pub(super) left_out: Vec<LeftOut>,
    /// The number of curves that the paths name.
    pub(super) steps: usize,
}

/// What an end joins.
#[derive(Clone, Copy, Debug)]
pub(super) struct Joining {
    /// The number of the object that is joined there.
    pub(super) neighbour: Option<u32>,
    /// Whether a rail is interrupted there.
    pub(super) is_gapped: bool,
}

/// The first line of a track object up to what only its kind has.
struct Head {
    number: u32,
    layer: u32,
    scale: Option<Scale>,
    /// Whether the piece looks other than plain track does.
    has_look: bool,
    has_options: bool,
}

/// The lines of a track object.
#[derive(Debug, Default)]
struct Lines {
    body: TrackBody,
    joining: Vec<Joining>,
    has_heights: bool,
}

impl Head {
    fn read(record: &Record<'_>, words: &mut Words<'_>) -> Option<Self> {
        let number = words.index()?;
        let (mut layer, mut options, mut look) = (0, 0, 0.0);
        if record.version.has_layers() {
            layer = words.index()?;
            options = words.flags()?;
            let [first, second] = words.numbers()?;
            // A turnout tells its position first, and any other track its colour.
            look = if record.keyword == TURNOUT {
                second
            } else {
                f64::max(first.abs(), second.abs())
            };
        }
        let scale = scales::scale(words.word()?).map(|(scale, _)| scale);
        let visibility = words.flags()?;
        let is_plain = if record.version.has_layers() {
            PLAIN_LOOKS.contains(&visibility)
        } else {
            visibility != 0
        };
        Some(Self {
            number,
            layer,
            scale,
            has_look: !is_plain || look.abs() > 0.0 || options & RAIL_WIDTH != 0,
            has_options: options & !RAIL_WIDTH != 0,
        })
    }
}

impl TrackObject {
    /// Reads a record with one of the [`KEYWORDS`]; `None` if it is damaged.
    pub(super) fn read(record: &Record<'_>) -> Option<Self> {
        if !record.is_whole {
            return None;
        }
        let mut words = record.head;
        let head = Head::read(record, &mut words)?;
        let Lines {
            mut body,
            joining,
            has_heights,
        } = Lines::read(&record.body, record.version)?;
        let steps = body.paths.iter().flat_map(|path| &path.ways).map(Vec::len);
        let steps = steps.sum();
        let mut label = None;
        let ways = match record.keyword {
            "TURNTABLE" => {
                let ends = &body.endpoints;
                Some(plain_track::turntable(&mut words, ends, record.version)?)
            }
            TURNOUT => {
                let placement = origin(&mut words, record.version)?;
                label = labelled(Title::new(&words.escaped_text()?));
                for part in &mut body.parts {
                    if let Part::Track(curve) = part {
                        *curve = curve.placed(placement);
                    }
                }
                shape::ways(&body).and_then(|ways| shape::fitted(&body.endpoints, ways))
            }
            _ => {
                let curves = single(record, &mut words, &body)?;
                shape::fitted(&body.endpoints, vec![(String::new(), vec![curves])])
            }
        };
        let has_ways = ways.is_some();
        let is_told = record.keyword != TURNOUT || !body.paths.is_empty();
        let left_out = [
            (head.has_options, LeftOut::View),
            (head.has_look, LeftOut::TrackLook),
            (has_heights, LeftOut::Heights),
        ];
        Some(Self {
            line: record.line,
            number: head.number,
            layer: head.layer,
            scale: head.scale,
            label,
            shape: ways.map_or(ImportedShape::Ends(body.endpoints), ImportedShape::Ways),
            joining,
            has_broken_ways: is_told && !has_ways,
            left_out: left_out
                .into_iter()
                .filter_map(|(is_there, what)| is_there.then_some(what))
                .collect(),
            steps,
        })
    }
}

impl Lines {
    fn read(lines: &[&str], version: FormatVersion) -> Option<Self> {
        let mut read = Self::default();
        for line in lines {
            let mut words = Words::new(line);
            let kind = SegmentKind::read(&mut words);
            let Some(kind) = kind.filter(|kind| ['E', 'T'].contains(&kind.letter)) else {
                read.body.add(line)?;
                continue;
            };
            let neighbour = if kind.letter == 'T' {
                Some(words.index()?)
            } else {
                None
            };
            read.body.endpoints.push(track_body::endpoint(&mut words)?);
            let height = words.flags().unwrap_or(NO_HEIGHT);
            read.has_heights |= height & HEIGHT_KIND != NO_HEIGHT;
            let is_gapped = if kind.has_details() {
                last_options(&mut words).is_some_and(|options| options & GAP != 0)
            } else {
                version.has_gaps() && height & OLD_GAP != 0
            };
            read.joining.push(Joining {
                neighbour,
                is_gapped,
            });
        }
        (read.joining.len() <= MOST_ENDS).then_some(read)
    }
}

/// Reads `dx dy height height visible height-options options` after the kind of the height, where a
/// name may stand for the first height.
fn last_options(words: &mut Words<'_>) -> Option<i64> {
    let _offset: [f64; 2] = words.numbers()?;
    if words.is_at_text() {
        words.escaped_text()?;
    } else {
        words.number()?;
    }
    let _height = words.number()?;
    let _is_visible = words.flags()?;
    let _of_height = words.flags()?;
    words.flags()
}
fn labelled(title: Title) -> Option<Arc<ImportedAs>> {
    let Title {
        brand,
        description,
        number,
    } = title;
    let is_empty = [&brand, &description, &number].map(String::is_empty) == [true; 3];
    (!is_empty).then(|| {
        Arc::new(ImportedAs {
            tool: TOOL.to_owned(),
            brand,
            number,
            name: description,
        })
    })
}

/// The chain of curves of track with a single way between two ends.
fn single(record: &Record<'_>, words: &mut Words<'_>, body: &TrackBody) -> Option<Vec<Curve>> {
    let [first, second] = body.endpoints.as_slice() else {
        return None;
    };
    let version = record.version;
    let curves = match record.keyword {
        "STRAIGHT" => vec![Curve::between(first.position, second.position).ok()?],
        "CURVE" => vec![plain_track::arc(words, &body.endpoints, version)?],
        "JOINT" => vec![plain_track::easement(words, version)?],
        "BEZIER" => vec![track_body::bezier(words)?],
        _ => body.parts.iter().filter_map(Part::curve).copied().collect(),
    };
    (!curves.is_empty()).then_some(curves)
}
