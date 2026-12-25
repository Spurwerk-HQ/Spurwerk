// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the format calls a part.

use spwk_catalogue::api::Measures;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Shape;

use crate::file::Crossingpoint;
use crate::file::Leg;
use crate::file::PartKind;
use crate::file::Switchpoint;
use crate::write_part::Way;

/// What is known of a part.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Known<'a> {
    /// The maker's measures, if an article is known.
    pub(crate) measures: Option<&'a Measures>,
    pub(crate) ends: usize,
    /// Whether track ends in the part.
    pub(crate) has_open_way: bool,
    pub(crate) ways: &'a [Way],
    pub(crate) legs: &'a [Switchpoint],
    pub(crate) crossings: &'a [Crossingpoint],
}

/// The name for a part. What the measures do not tell comes from the shape, which a mirrored
/// piece also changes.
pub(crate) fn kind(known: Known<'_>) -> PartKind {
    match known.measures {
        Some(Measures::Turntable { .. }) => PartKind::Turntable,
        Some(Measures::TransferTable { .. }) => PartKind::TransferTable,
        Some(Measures::Flex { .. }) => PartKind::Flex,
        _ => of_shape(known),
    }
}

fn of_shape(known: Known<'_>) -> PartKind {
    let (ends, ways) = (known.ends, known.ways.len());
    if known.has_open_way {
        return if ways == 1 {
            PartKind::Buffer
        } else {
            PartKind::Unknown
        };
    }
    if known.legs.is_empty() {
        return match known.crossings {
            [] if ways > 0 && ends == 2 * ways => of_curves(known.ways),
            [_] if ways == 2 && ends == 4 => PartKind::Crossing,
            _ => PartKind::Unknown,
        };
    }
    let first = known.legs.first().map(|leg| leg.from);
    let is_fan = known.legs.len() == ways && known.legs.iter().all(|leg| Some(leg.from) == first);
    match ends {
        3 if is_fan => turnout(known.legs),
        4 if is_fan => PartKind::ThreeWay,
        5 if is_fan => PartKind::FourWay,
        4 if known
            .crossings
            .iter()
            .any(|one| is_through(one, known.legs)) =>
        {
            PartKind::SlipSwitch
        }
        4 if !is_fan => PartKind::Crossover,
        _ => PartKind::Unknown,
    }
}

/// Whether two through ways cross here.
fn is_through(crossing: &Crossingpoint, legs: &[Switchpoint]) -> bool {
    let is_leg = |from, to| {
        let mut legs = legs.iter();
        legs.any(|leg| leg.leg == Leg::N && [[from, to], [to, from]].contains(&[leg.from, leg.to]))
    };
    is_leg(crossing.from1, crossing.to1) && is_leg(crossing.from2, crossing.to2)
}

fn of_curves(ways: &[Way]) -> PartKind {
    let curves = || ways.iter().flat_map(|way| &way.curves);
    let is_straight = |curve: &Curve| curve.shape() == Shape::Straight;
    let is_arc = |curve: &Curve| matches!(curve.shape(), Shape::Arc { .. });
    if curves().all(is_straight) {
        PartKind::Straight
    } else if curves().all(is_arc) {
        PartKind::Curve
    } else {
        PartKind::Flex
    }
}

fn turnout(legs: &[Switchpoint]) -> PartKind {
    let has = |leg| legs.iter().any(|one| one.leg == leg);
    match (has(Leg::N), has(Leg::L)) {
        (true, true) => PartKind::TurnoutLeft,
        (true, false) => PartKind::TurnoutRight,
        (false, _) => PartKind::Turnout,
    }
}
