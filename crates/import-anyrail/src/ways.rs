// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Makes the shape of a part of its ways.

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Route;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;

use crate::budget::Budget;
use crate::budget::Spent;
use crate::way::Way;

/// The least number of exits of a turntable. A part with fewer ends may be a crossing.
const EXITS: usize = 5;
/// How far the exits of a turntable may differ in their distance from its middle, in millimetres.
const ROUND: f64 = 1.0;
/// How far two exits of a turntable may lie off one line and still share a place of its bridge, in
/// millimetres.
const ON_ONE_LINE: f64 = 0.1;

/// The `ways` after those on both sides of `gap` run on over it. The `budget` counts their curves.
///
/// # Errors
///
/// Returns an error if the budget is spent.
pub(crate) fn joined_by(gap: &Way, ways: Vec<Way>, budget: &mut Budget) -> Result<Vec<Way>, Spent> {
    let [Some(from), Some(to)] = gap.ends else {
        return Ok(ways);
    };
    let is_beside = |way: &Way| [from, to].iter().any(|end| way.ends.contains(&Some(*end)));
    let (beside, mut ways): (Vec<_>, Vec<_>) = ways.into_iter().partition(is_beside);
    let leading_to = |end| {
        let ways = beside.iter().enumerate();
        ways.filter_map(move |(number, way)| Some((number, way.to(end)?)))
    };
    let after: Vec<_> = leading_to(to)
        .map(|(number, way)| (number, way.reversed()))
        .collect();
    for (number, before) in leading_to(from) {
        // A way between both sides does not follow itself.
        for (_, after) in after.iter().filter(|(other, _)| *other != number) {
            let curves = [&before.curves, &gap.curves, &after.curves];
            budget.spend(curves.iter().map(|curves| curves.len()).sum::<usize>() + 1)?;
            let ([start, _], [_, end]) = (before.ends, after.ends);
            ways.push(Way {
                ends: [start, end],
                curves: curves.into_iter().flatten().copied().collect(),
            });
        }
    }
    Ok(ways)
}

/// The shape with these ways, if they fit the ends and lead to each of them.
pub(crate) fn geometry(ends: &[Pose], ways: &[Way]) -> Option<TrackGeometry> {
    let fitted: Option<Vec<_>> = ways.iter().map(|way| way.fitted(ends)).collect();
    let fitted = fitted?;
    let numbered = |(number, way): (usize, &Vec<Curve>)| {
        let name = (number + 1).to_string();
        (name, vec![way.clone()])
    };
    let shape = TrackGeometry::new(ends.to_vec(), fitted.iter().enumerate().map(numbered)).ok()?;
    let tips = |route: &Route| [route.from(), route.to()];
    let mut reached = BTreeSet::new();
    let mut is_shared = false;
    for end in shape.routes().flat_map(tips).flatten() {
        is_shared |= !reached.insert(end);
    }
    let is_reached = |end: usize| reached.contains(&EndpointIndex(end));
    if !(0..ends.len()).all(is_reached) {
        return None;
    }
    if is_shared {
        return Some(shape);
    }
    // Ways that share no end are open at the same time.
    TrackGeometry::new(ends.to_vec(), [(String::new(), fitted)]).ok()
}

/// The ways over the bridge of a turntable, which is its only line: one from each exit straight
/// across the pit. `None` if the part is no turntable.
pub(crate) fn over_bridge(lines: &[Curve], exits: &[Pose]) -> Option<TrackGeometry> {
    let [bridge] = lines else {
        return None;
    };
    if exits.len() < EXITS || !matches!(bridge.shape(), Shape::Straight) {
        return None;
    }
    let [start, end] = [bridge.start(), bridge.end()];
    let middle = start.position.midpoint(end.position);
    let distance = |exit: &Pose| exit.position.distance(middle);
    let radius = distance(exits.first()?);
    if exits
        .iter()
        .any(|exit| (distance(exit) - radius).abs() > ROUND)
    {
        return None;
    }
    let across = |exit: DVec2| middle * 2.0 - exit;
    let mut positions = Vec::new();
    for (number, exit) in exits.iter().enumerate() {
        let opposite = across(exit.position);
        let mut earlier = exits.iter().take(number);
        if earlier.any(|other| other.position.distance(opposite) <= ON_ONE_LINE) {
            continue;
        }
        let way = Curve::between(exit.position, opposite).ok()?;
        positions.push(((number + 1).to_string(), vec![vec![way]]));
    }
    TrackGeometry::new(exits.to_vec(), positions).ok()
}
