// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A track object of a layout file.

use std::sync::Arc;

use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::ImportedAs;

use super::plain_track;
use super::record::Record;
use crate::importer::TOOL;
use crate::scales;
use crate::shape;
use crate::title::Title;
use crate::track_body;
use crate::track_body::TrackBody;
use crate::words::Words;

/// The keywords of track.
pub(super) const KEYWORDS: [&str; 7] = [
    "STRAIGHT",
    "CURVE",
    "JOINT",
    "BEZIER",
    "CORNU",
    "TURNOUT",
    "TURNTABLE",
];
/// The most ends of a piece, one for every degree of a turntable.
const MOST_ENDS: usize = 360;
/// How far an end may lie from its track, which is how far XTrackCAD joins ends.
pub(super) const REACH: Length = Length::from_inches(0.1);
/// How far an end may lie from its track and still be where the file says, in millimetres.
const EXACT: f64 = 0.05;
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
    /// For each end the number of the object that is joined there.
    pub(super) joined: Vec<Option<u32>>,
    /// Whether the ways in the file do not lead to the ends.
    pub(super) has_broken_ways: bool,
    pub(super) left_out: Vec<LeftOut>,
    /// The number of curves that the paths name.
    pub(super) steps: usize,
}

/// The lines of a track object.
#[derive(Debug, Default)]
struct Lines {
    body: TrackBody,
    joined: Vec<Option<u32>>,
    has_heights: bool,
}

impl TrackObject {
    /// Reads a record with one of the [`KEYWORDS`]; `None` if it is damaged.
    pub(super) fn read(record: &Record<'_>) -> Option<Self> {
        if !record.is_whole {
            return None;
        }
        let mut words = record.head;
        let number = words.index()?;
        let layer = words.index()?;
        let options = words.flags()?;
        let colour = words.number()?;
        let width = words.number()?;
        let scale = scales::scale(words.word()?).map(|(scale, _)| scale);
        let look = words.flags()?;
        let has_look =
            !PLAIN_LOOKS.contains(&look) || [colour, width].iter().any(|value| value.abs() > 0.0);

        let Lines {
            mut body,
            joined,
            has_heights,
        } = Lines::read(&record.body)?;
        let steps = body.paths.iter().flat_map(|path| &path.ways).map(Vec::len);
        let steps = steps.sum();
        let mut label = None;
        let ways = match record.keyword {
            "TURNTABLE" => Some(plain_track::turntable(&mut words, &body.endpoints)?),
            "TURNOUT" => {
                let (placement, title) = placed(&mut words)?;
                label = labelled(title);
                for curve in body.parts.iter_mut().flatten() {
                    *curve = curve.placed(placement);
                }
                compound(&mut body)
            }
            keyword => {
                let curves = single(keyword, &mut words, &body)?;
                let ways = vec![(String::new(), vec![curves])];
                fitted(&mut body.endpoints, ways)
            }
        };
        let has_ways = ways.is_some();
        let is_told = record.keyword != "TURNOUT" || !body.paths.is_empty();
        let left_out = [
            (options != 0, LeftOut::View),
            (has_look, LeftOut::TrackLook),
            (has_heights, LeftOut::Heights),
        ];
        Some(Self {
            line: record.line,
            number,
            layer,
            scale,
            label,
            shape: ways.map_or(ImportedShape::Ends(body.endpoints), ImportedShape::Ways),
            joined,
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
    fn read(lines: &[&str]) -> Option<Self> {
        let mut read = Self::default();
        for line in lines {
            let mut words = Words::new(line);
            let keyword = words.word()?;
            let joined = match keyword.trim_end_matches(|digit: char| digit.is_ascii_digit()) {
                "T" => Some(words.index()?),
                "E" => None,
                _ => {
                    read.body.add(line)?;
                    continue;
                }
            };
            read.body.endpoints.push(track_body::endpoint(&mut words)?);
            read.joined.push(joined);
            let height = words.flags().unwrap_or(NO_HEIGHT);
            read.has_heights |= height & HEIGHT_KIND != NO_HEIGHT;
        }
        (read.joined.len() <= MOST_ENDS).then_some(read)
    }
}

/// Reads `x y [height] angle "title"`; the oldest files have no height.
fn placed(words: &mut Words<'_>) -> Option<(Placement, Title)> {
    let [x, y, mut clockwise] = words.numbers()?;
    if !words.is_at_text() {
        clockwise = words.number()?;
    }
    let turn = Angle::from_degrees(-clockwise);
    let placement = Placement::new(track_body::point(x, y), turn);
    Some((placement, Title::new(&words.escaped_text()?)))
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
fn single(keyword: &str, words: &mut Words<'_>, body: &TrackBody) -> Option<Vec<Curve>> {
    let [first, second] = body.endpoints.as_slice() else {
        return None;
    };
    let curves = match keyword {
        "STRAIGHT" => vec![Curve::between(first.position, second.position).ok()?],
        "CURVE" => vec![plain_track::arc(words, &body.endpoints)?],
        "JOINT" => vec![plain_track::easement(words)?],
        "BEZIER" => vec![track_body::bezier(words)?],
        _ => body.parts.iter().copied().flatten().collect(),
    };
    (!curves.is_empty()).then_some(curves)
}

fn compound(body: &mut TrackBody) -> Option<TrackGeometry> {
    let ways = shape::ways(body)?;
    fitted(&mut body.endpoints, ways)
}

/// The shape with these ways, if each leads to an end and each end has one. Ends that only lie
/// near to their way move there.
fn fitted(ends: &mut [Pose], ways: Vec<(String, Vec<Vec<Curve>>)>) -> Option<TrackGeometry> {
    let curves = ways.iter().flat_map(|(_, ways)| ways);
    let outer = |way: &Vec<Curve>| Some([way.first()?.start(), way.last()?.end()]);
    let tips: Vec<_> = curves.filter_map(outer).flatten().collect();
    let mut fitted = ends.to_vec();
    for end in &mut fitted {
        let gap = |tip: &Pose| tip.position.distance(end.position);
        let nearest = tips
            .iter()
            .min_by(|one, other| gap(one).total_cmp(&gap(other)))?;
        let distance = gap(nearest);
        if distance > REACH.millimetres() {
            return None;
        }
        if distance > EXACT {
            end.position = nearest.position;
        }
    }
    let shape = TrackGeometry::new(fitted, ways).ok()?;
    let has_loose_way = shape
        .routes()
        .any(|way| way.from().is_none() && way.to().is_none());
    (!has_loose_way).then_some(shape)
}
