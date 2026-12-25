// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A track object of a layout file.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Cover;
use spwk_track::api::ImportedAs;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;
use spwk_track::api::is_height;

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
/// The bits of the option of an end that tell what its height is.
const HEIGHT_KIND: i64 = 0b111;
const NO_HEIGHT: i64 = 0;
const SET_HEIGHT: i64 = 1;
/// The height is left out of what XTrackCAD works out.
const IGNORED_HEIGHT: i64 = 4;
/// The visibility of track without anything special in old files.
const PLAIN: i64 = -1;
/// The bits of the visibility.
const VISIBLE: i64 = 2;
const NO_SLEEPERS: i64 = 4;
const ON_BRIDGE: i64 = 8;
const ON_ROADBED: i64 = 16;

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
    /// The heights that are set, by the number of the end.
    pub(super) heights: BTreeMap<usize, Length>,
    pub(super) bed: TrackBed,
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
    bed: TrackBed,
    /// Whether the piece has a colour or a line width of its own.
    has_look: bool,
    has_options: bool,
}

/// The lines of a track object.
#[derive(Debug, Default)]
struct Lines {
    body: TrackBody,
    joining: Vec<Joining>,
    heights: BTreeMap<usize, Length>,
    left_out: Vec<LeftOut>,
}

/// What an end says about its height.
enum EndHeight {
    None,
    /// It is set.
    Set(Length),
    /// It is not one that a plan can keep.
    LeftOut(LeftOut),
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

        Some(Self {
            number,
            layer,
            scale,
            bed: bed(visibility, record.version),
            has_look: look.abs() > 0.0 || options & RAIL_WIDTH != 0,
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
            heights,
            mut left_out,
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
        left_out.extend(head.has_options.then_some(LeftOut::View));
        left_out.extend(head.has_look.then_some(LeftOut::TrackLook));
        Some(Self {
            line: record.line,
            number: head.number,
            layer: head.layer,
            scale: head.scale,
            label,
            shape: ways.map_or(ImportedShape::Ends(body.endpoints), ImportedShape::Ways),
            joining,
            has_broken_ways: is_told && !has_ways,
            left_out,
            heights,
            bed: head.bed,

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
            match EndHeight::read(height, words) {
                EndHeight::None => {}
                EndHeight::Set(height) => {
                    read.heights.insert(read.joining.len(), height);
                }
                EndHeight::LeftOut(what) => read.left_out.push(what),
            }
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

impl EndHeight {
    /// Reads `dx dy height`, which may follow the option of an end.
    fn read(option: i64, mut words: Words<'_>) -> Self {
        match option & HEIGHT_KIND {
            NO_HEIGHT => Self::None,
            SET_HEIGHT => {
                let _label: Option<[f64; 2]> = words.numbers();
                let height = words.number().map(Length::from_inches);
                let height = height.filter(|height| is_height(*height));
                height.map_or(Self::LeftOut(LeftOut::Heights), Self::Set)
            }
            IGNORED_HEIGHT => Self::LeftOut(LeftOut::Heights),
            // Only what XTrackCAD writes there: a height or grade that it works out, or a name.
            _ => Self::LeftOut(LeftOut::View),
        }
    }
}

/// What the visibility of track says about its bed.
fn bed(visibility: i64, version: FormatVersion) -> TrackBed {
    if visibility == PLAIN {
        return TrackBed::default();
    }
    let visible = if version.has_layers() { VISIBLE } else { !0 };
    TrackBed {
        cover: if visibility & visible == 0 {
            Cover::Hidden
        } else {
            Cover::Open
        },
        support: if visibility & ON_BRIDGE != 0 {
            Support::Bridge
        } else if visibility & ON_ROADBED != 0 {
            Support::Roadbed
        } else {
            Support::Ground
        },
        sleepers: if visibility & NO_SLEEPERS != 0 {
            Sleepers::Covered
        } else {
            Sleepers::Visible
        },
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

/// What the title of an object says about it, if it says anything.
pub(super) fn labelled(title: Title) -> Option<Arc<ImportedAs>> {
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
