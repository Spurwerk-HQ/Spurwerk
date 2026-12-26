// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A part with track: its ends and the ways between them.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;

use crate::geometry;
use crate::geometry::End;
use crate::geometry::Line;
use crate::schema::Name;
use crate::schema::track;
use crate::value::Node;
use crate::value::ObjectId;
use crate::way::LOOSE;
use crate::way::Way;
use crate::way_finder;
use crate::ways;

/// The most lines, ends and ways of a part.
const MOST: usize = 1000;
/// The collections of the lines that vehicles run on.
const LINES: [Name; 4] = [Name::Straights, Name::Curves, Name::Bends, Name::Gaps];

/// Whether vehicles can run on a part.
pub(crate) fn has_track(part: Node<'_>) -> bool {
    let mut lines = LINES.into_iter().flat_map(|name| part.objects(name));
    is_flexible(part) || lines.any(|line| !geometry::is_point(line))
}

/// Whether a part is flexible track, which has no shape of its own.
pub(crate) fn is_flexible(part: Node<'_>) -> bool {
    part.object(Name::Flex).is_some()
}

/// The first line of a part, which tells the gauge and the scale as every other line does.
pub(crate) fn first_line(part: Node<'_>) -> Option<Node<'_>> {
    let mut lines = LINES.into_iter().flat_map(|name| part.objects(name));
    part.object(Name::Flex).or_else(|| lines.next())
}

/// The track of a part.
#[derive(Clone, Debug)]
pub(crate) struct PartTrack {
    pub(crate) ends: Vec<End>,
    /// `None` if no ways lead to the ends.
    pub(crate) geometry: Option<TrackGeometry>,
    /// How many insulating gaps its ways run over.
    pub(crate) gaps: usize,
}

impl PartTrack {
    /// Reads a part; `None` if a line or an end makes no sense. An end that only `joined` names is
    /// an end as well.
    pub(crate) fn read(part: Node<'_>, joined: &BTreeSet<ObjectId>) -> Option<Self> {
        if let Some(flex) = part.object(Name::Flex) {
            return Self::flexible(flex);
        }
        let ends = ends(part, joined)?;
        let lines: Option<Vec<_>> = LINES
            .into_iter()
            .flat_map(|name| part.objects(name))
            .map(Line::read)
            .collect();
        let lines = lines?;
        if ends.is_empty() || ends.len() > MOST || lines.len() > MOST {
            return None;
        }
        let curves: Vec<_> = lines.iter().map(|line| line.curve).collect();
        if let Some(geometry) = ways::over_bridge(&curves, &poses(&ends)) {
            return Some(Self {
                ends,
                geometry: Some(geometry),
                gaps: 0,
            });
        }
        let ends = ends_of_lines(ends, &curves);
        let (ends, ways) = stepped(part, &lines, ends);
        let poses = poses(&ends);
        let found = |tolerance| {
            let ways = way_finder::ways(&curves, &poses, tolerance);
            ways::geometry(&poses, &ways)
        };
        let geometry = ways::geometry(&poses, &ways);
        let geometry = geometry.or_else(|| {
            [TrackGeometry::LARGEST_GAP, LOOSE]
                .into_iter()
                .find_map(found)
        });
        Some(Self {
            ends,
            geometry,
            gaps: part.count(Name::Gaps),
        })
    }

    fn flexible(flex: Node<'_>) -> Option<Self> {
        let end = |name| End::read(flex.object(name)?);
        let ends = [end(Name::Start)?, end(Name::End)?];
        let curve = geometry::flexible(flex, ends)?;
        let way = Way {
            ends: [Some(0), Some(1)],
            curves: vec![curve],
        };
        Some(Self {
            geometry: ways::geometry(&poses(&ends), &[way]),
            ends: ends.to_vec(),
            gaps: 0,
        })
    }
}

/// The ends of a part, each once.
fn ends(part: Node<'_>, joined: &BTreeSet<ObjectId>) -> Option<Vec<End>> {
    let own = part.objects(Name::Ends).chain(part.objects(Name::FlexEnds));
    let others = part.objects(Name::OtherEnds);
    let others = others.filter(|end| joined.contains(&end.id));
    let mut seen = BTreeSet::new();
    let ends = own.chain(others).filter(|end| seen.insert(end.id));
    ends.map(End::read).collect()
}

fn poses(ends: &[End]) -> Vec<Pose> {
    ends.iter().map(|end| end.pose).collect()
}

/// The ends at which a line ends. Others stand beside the track for whatever joins it there, such
/// as a platform, or look back along the line of a buffer stop.
fn ends_of_lines(ends: Vec<End>, lines: &[Curve]) -> Vec<End> {
    let tips = lines.iter();
    let tips = tips.flat_map(|line| [line.start().reversed(), line.end()]);
    let tips: Vec<_> = tips.collect();
    let is_tip = |end: &End| {
        tips.iter().any(|tip| {
            let turn = (tip.direction - end.pose.direction).normalised().abs();
            let distance = tip.position.distance(end.pose.position);
            distance <= LOOSE.millimetres() && turn < Angle::QUARTER_TURN
        })
    };
    if ends.iter().any(is_tip) {
        ends.into_iter().filter(is_tip).collect()
    } else {
        ends
    }
}

/// The ways that a part describes step by step, with the ends that they lead between. An
/// insulating gap is a way of its own there; here it joins the ways on both sides, and the ends
/// beside it are none.
fn stepped(part: Node<'_>, lines: &[Line], ends: Vec<End>) -> (Vec<End>, Vec<Way>) {
    let lines: BTreeMap<_, _> = lines.iter().map(|line| (line.id, line)).collect();
    let mut ways = Vec::new();
    let mut gaps = Vec::new();
    for step in part.objects(Name::Steps).take(MOST) {
        let route = step.object(Name::Route).unwrap_or(step);
        let mut is_gap = false;
        let mut curves = Some(Vec::new());
        for segment in route.objects(Name::Segments) {
            let line = segment.object(Name::Track);
            is_gap |= line.is_some_and(|line| line.class() == &track::GAP);
            let line = line.and_then(|line| lines.get(&line.id));
            let [from, to] = [Name::From, Name::To].map(|name| segment.number(name));
            // Some ways begin or end with nothing of a line.
            if from == to {
                continue;
            }
            let part = line.and_then(|line| line.part(from?, to?));
            curves = curves.zip(part).map(|(mut curves, part)| {
                curves.push(part);
                curves
            });
        }
        let numbers = [Name::From, Name::To].map(|name| {
            let id = step.object(name)?.id;
            ends.iter().position(|end| end.id == id)
        });
        let way = Way::along(&curves.unwrap_or_default(), numbers, &poses(&ends));
        if is_gap { &mut gaps } else { &mut ways }.push(way);
    }
    if gaps.is_empty() {
        return (ends, ways);
    }
    let inner: BTreeSet<_> = gaps.iter().flat_map(|gap| gap.ends).flatten().collect();
    for gap in gaps {
        ways = ways::joined_by(&gap, ways, MOST);
    }
    let outer = (0..ends.len()).filter(|end| !inner.contains(end));
    let outer: Vec<_> = outer.collect();
    for way in &mut ways {
        way.ends = way
            .ends
            .map(|end| outer.iter().position(|outer| Some(*outer) == end));
    }
    let ends = outer.iter().filter_map(|end| ends.get(*end).copied());
    (ends.collect(), ways)
}
