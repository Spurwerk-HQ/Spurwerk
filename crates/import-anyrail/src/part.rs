// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A part with track: its ends and the ways between them.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_shared_kernel::api::Angle;

use crate::budget::Budget;
use crate::budget::Spent;
use crate::budget::TrackBudget;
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

/// The most lines and steps of a part.
const MOST: usize = 1000;
/// The most curves that the steps of a part name, since many may name the same one.
const MOST_CURVES: usize = 10_000;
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
    /// an end as well. Once the comparisons of the `budget` are spent, no ways are looked for.
    pub(crate) fn read(
        part: Node<'_>,
        joined: &BTreeSet<ObjectId>,
        budget: &mut TrackBudget,
    ) -> Option<Self> {
        let TrackBudget {
            comparisons: budget,
            conversions,
        } = budget;
        if let Some(flex) = part.object(Name::Flex) {
            return Self::flexible(flex, conversions);
        }
        let lines = LINES.iter().map(|name| part.count(*name));
        if lines.sum::<usize>() > MOST {
            return None;
        }
        let ends = ends(part, joined)?;
        let lines: Option<Vec<_>> = LINES
            .into_iter()
            .flat_map(|name| part.objects(name))
            .map(|line| Line::read(line, conversions))
            .collect();
        let lines = lines?;
        if ends.is_empty() || ends.len() > ImportedPiece::MOST_ENDS {
            return None;
        }
        let steps = part.count(Name::Steps).min(MOST);
        let comparisons = ends.len() * (ends.len() + 2 * lines.len() + steps);
        if budget.spend(comparisons).is_err() {
            return Some(Self {
                ends,
                geometry: None,
                gaps: 0,
            });
        }
        let curves: Vec<_> = lines.iter().map(|line| line.curve).collect();
        let bridge = ways::over_bridge(&curves, &poses(&ends));
        let gaps = part.count(Name::Gaps);
        let (ends, geometry, gaps) = if bridge.is_some() {
            (ends, bridge, 0)
        } else {
            let (ends, geometry) = with_ways(part, &lines, &curves, ends, budget);
            (ends, geometry, gaps)
        };
        Some(Self {
            ends,
            geometry,
            gaps,
        })
    }

    fn flexible(flex: Node<'_>, conversions: &mut Budget) -> Option<Self> {
        let end = |name| End::read(flex.object(name)?);
        let ends = [end(Name::Start)?, end(Name::End)?];
        let curve = geometry::flexible(flex, ends, conversions)?;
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

/// The ends of a part, each once, up to the first that is too many.
fn ends(part: Node<'_>, joined: &BTreeSet<ObjectId>) -> Option<Vec<End>> {
    let own = part.objects(Name::Ends).chain(part.objects(Name::FlexEnds));
    let others = part.objects(Name::OtherEnds);
    let others = others.filter(|end| joined.contains(&end.id));
    let mut seen = BTreeSet::new();
    let ends = own.chain(others).filter(|end| seen.insert(end.id));
    let ends = ends.take(ImportedPiece::MOST_ENDS + 1);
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

/// The ends of a part that lie at its track, with the shape of the ways between them.
fn with_ways(
    part: Node<'_>,
    lines: &[Line],
    curves: &[Curve],
    ends: Vec<End>,
    budget: &mut Budget,
) -> (Vec<End>, Option<TrackGeometry>) {
    let ends = ends_of_lines(ends, curves);
    let stepped = budget.within(MOST_CURVES, |budget| stepped(part, lines, &ends, budget));
    let (ends, ways) = stepped.unwrap_or_else(|Spent| (ends, Vec::new()));
    let poses = poses(&ends);
    if budget.spend(ways.len() * ends.len()).is_err() {
        return (ends, None);
    }
    let mut found = |tolerance| {
        let ways = way_finder::ways(curves, &poses, tolerance, budget).ok()?;
        ways::geometry(&poses, &ways)
    };
    let geometry = ways::geometry(&poses, &ways);
    let geometry = geometry
        .or_else(|| found(TrackGeometry::LARGEST_GAP))
        .or_else(|| found(LOOSE));
    (ends, geometry)
}

/// The ways that a part describes step by step, with the ends that they lead between. An
/// insulating gap is a way of its own there; here it joins the ways on both sides, and the ends
/// beside it are none.
///
/// # Errors
///
/// Returns an error if the ways have more curves than the `budget` allows.
fn stepped(
    part: Node<'_>,
    lines: &[Line],
    ends: &[End],
    budget: &mut Budget,
) -> Result<(Vec<End>, Vec<Way>), Spent> {
    let lines: BTreeMap<_, _> = lines.iter().map(|line| (line.id, line)).collect();
    let numbers: BTreeMap<_, _> = ends.iter().map(|end| end.id).zip(0..).collect();
    let poses = poses(ends);
    let mut ways = Vec::new();
    let mut gaps = Vec::new();
    for step in part.objects(Name::Steps).take(MOST) {
        let route = step.object(Name::Route).unwrap_or(step);
        budget.spend(route.count(Name::Segments))?;
        let (curves, is_gap) = curves_along(route, &lines);
        let ends = [Name::From, Name::To].map(|name| numbers.get(&step.object(name)?.id).copied());
        let way = Way::along(&curves.unwrap_or_default(), ends, &poses);
        if is_gap { &mut gaps } else { &mut ways }.push(way);
    }
    let inner: BTreeSet<_> = gaps.iter().flat_map(|gap| gap.ends).flatten().collect();
    let outer: Vec<_> = (0..ends.len()).filter(|end| !inner.contains(end)).collect();
    // Gaps at every end tell no way.
    if outer.is_empty() {
        return Ok((ends.to_vec(), Vec::new()));
    }
    for gap in gaps {
        ways = ways::joined_by(&gap, ways, budget)?;
        if ways.len() > MOST {
            return Err(Spent);
        }
    }
    for way in &mut ways {
        way.ends = way
            .ends
            .map(|end| outer.iter().position(|outer| Some(*outer) == end));
    }
    let ends = outer.iter().filter_map(|end| ends.get(*end).copied());
    Ok((ends.collect(), ways))
}

/// The curves along a route, unless one of them makes no sense, and whether it runs over an
/// insulating gap.
fn curves_along(route: Node<'_>, lines: &BTreeMap<ObjectId, &Line>) -> (Option<Vec<Curve>>, bool) {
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
    (curves, is_gap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::basics::POINT;
    use crate::schema::part::PART;
    use crate::value::Objects;
    use crate::value::Value;

    #[test]
    fn the_lines_of_a_part_are_counted_before_they_are_read() {
        let mut objects = Objects::default();
        let points = [0.0, 1.0, 2.0, 3.0].map(|x| {
            let point = objects.add(&POINT).unwrap();
            objects.set(point, Name::X, Value::Number(x));
            objects.set(point, Name::Y, Value::Number(0.0));
            Value::Object(point)
        });
        let bend = objects.add(&track::BEND).unwrap();
        objects.set(bend, Name::Points, Value::List(points.to_vec()));
        let part = objects.add(&PART).unwrap();
        objects.set(
            part,
            Name::Bends,
            Value::List(vec![Value::Object(bend); MOST + 1]),
        );

        let mut budget = TrackBudget::new();
        let part = objects.node(part).unwrap();
        assert!(PartTrack::read(part, &BTreeSet::new(), &mut budget).is_none());
        assert_eq!(budget, TrackBudget::new());
    }
}
