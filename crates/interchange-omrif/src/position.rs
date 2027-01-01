// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The positions of a part with moving points.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::file::Leg;

/// The most positions of one part; one with more opens each leg on its own.
const MOST_POSITIONS: usize = 64;

/// A way that a leg opens: its number among the ways of the part, its ends and its leg.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LegWay {
    pub(crate) way: usize,
    pub(crate) from: u64,
    pub(crate) leg: Leg,
}

/// The name of each position and the ways that are open in it. `ends` holds the ends of each way.
///
/// The ways of a position share no end, so that no two trains meet.
pub(crate) fn positions(ends: &[[u64; 2]], legs: &[LegWay]) -> Vec<(String, Vec<usize>)> {
    let moving: BTreeSet<_> = legs.iter().map(|leg| leg.way).collect();
    let fixed: Vec<_> = (0..ends.len())
        .filter(|way| !moving.contains(way))
        .collect();
    let open = if moving.is_empty() {
        without_legs(ends)
    } else {
        let mut open = combined(ends, legs);
        for (_, ways) in &mut open {
            let taken = ways.iter().filter_map(|way| ends.get(*way));
            let mut taken: BTreeSet<u64> = taken.flatten().copied().collect();
            for way in &fixed {
                let ends = ends.get(*way).into_iter().flatten();
                if ends.clone().all(|end| !taken.contains(end)) {
                    taken.extend(ends);
                    ways.push(*way);
                }
            }
        }
        open
    };
    let mut seen = BTreeSet::new();
    let ways = open.into_iter().map(|(name, ways)| (name, sorted(ways)));
    ways.filter(|(_, ways)| seen.insert(ways.clone())).collect()
}

/// One position with every way, or one for each if two ways share an end although nothing tells
/// which is open.
fn without_legs(ends: &[[u64; 2]]) -> Vec<(String, Vec<usize>)> {
    let all: Vec<_> = (0..ends.len()).collect();
    if are_apart(&all, ends) {
        return vec![(String::new(), all)];
    }
    all.into_iter()
        .map(|way| ((way + 1).to_string(), vec![way]))
        .collect()
}

/// Every choice of one leg at each end that has some, as far as the choices agree.
fn combined(ends: &[[u64; 2]], legs: &[LegWay]) -> Vec<(String, Vec<usize>)> {
    let mut by_end: BTreeMap<u64, Vec<LegWay>> = BTreeMap::new();
    for leg in legs {
        by_end.entry(leg.from).or_default().push(*leg);
    }
    let mut open = vec![(String::new(), Vec::new())];
    for choices in by_end.values() {
        let mut next: Vec<(String, Vec<usize>)> = Vec::new();
        for (name, ways) in &open {
            for choice in choices {
                if ways.contains(&choice.way) {
                    // The leg at the other end of an open way says nothing new.
                    next.push((name.clone(), ways.clone()));
                    continue;
                }
                if ways.iter().all(|way| !share_an_end(*way, choice.way, ends)) {
                    let mut ways = ways.clone();
                    ways.push(choice.way);
                    let name = format!("{name} {}", choice.leg.name());
                    next.push((name.trim_start().to_owned(), ways));
                }
            }
        }
        if next.is_empty() || next.len() > MOST_POSITIONS {
            let single = legs.iter();
            return single
                .map(|leg| (leg.leg.name().to_owned(), vec![leg.way]))
                .collect();
        }
        open = next;
    }
    open
}

/// Whether no two of `ways` share an end.
fn are_apart(ways: &[usize], ends: &[[u64; 2]]) -> bool {
    let mut seen = BTreeSet::new();
    let mut ends = ways.iter().filter_map(|way| ends.get(*way));
    ends.all(|[from, to]| seen.insert(from) && (from == to || seen.insert(to)))
}

/// Whether the ways `one` and `other` share an end.
fn share_an_end(one: usize, other: usize, ends: &[[u64; 2]]) -> bool {
    let [one, other] = [one, other].map(|way| ends.get(way).into_iter().flatten());
    one.clone()
        .any(|end| other.clone().any(|taken| taken == end))
}

fn sorted(mut ways: Vec<usize>) -> Vec<usize> {
    ways.sort_unstable();
    ways
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg(way: usize, from: u64, leg: Leg) -> LegWay {
        LegWay { way, from, leg }
    }

    fn names(positions: &[(String, Vec<usize>)]) -> Vec<(&str, &[usize])> {
        let positions = positions.iter();
        positions
            .map(|(name, ways)| (name.as_str(), ways.as_slice()))
            .collect()
    }

    #[test]
    fn a_turnout_opens_one_leg_at_a_time() {
        let positions = positions(&[[0, 1], [0, 2]], &[leg(0, 0, Leg::N), leg(1, 0, Leg::L)]);
        assert_eq!(names(&positions), [("N", &[0][..]), ("L", &[1])]);
    }

    #[test]
    fn a_double_slip_opens_two_ways_that_do_not_meet() {
        let ends = [[0, 2], [0, 3], [1, 3], [1, 2]];
        let legs = [
            leg(0, 0, Leg::N),
            leg(1, 0, Leg::L),
            leg(2, 1, Leg::N),
            leg(3, 1, Leg::R),
        ];
        let positions = positions(&ends, &legs);
        assert_eq!(names(&positions), [("N N", &[0, 2][..]), ("L R", &[1, 3])]);
    }

    #[test]
    fn a_crossing_is_open_both_ways() {
        let positions = positions(&[[0, 1], [2, 3]], &[]);
        assert_eq!(names(&positions), [("", &[0, 1][..])]);
    }

    #[test]
    fn ways_that_meet_without_legs_open_one_by_one() {
        let positions = positions(&[[0, 1], [0, 2]], &[]);
        assert_eq!(names(&positions), [("1", &[0][..]), ("2", &[1])]);
    }

    #[test]
    fn too_many_choices_open_each_leg_on_its_own() {
        let ends: Vec<_> = (0..20).map(|end| [end / 2, end + 100]).collect();
        let legs = (0..20_u64)
            .zip(0..)
            .map(|(end, way)| leg(way, end / 2, Leg::N));
        let legs: Vec<_> = legs.collect();
        assert_eq!(positions(&ends, &legs).len(), 20);
    }
}
