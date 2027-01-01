// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The heights along the track (R-TRK-7).
//!
//! The user sets the height of some ends. Between them the track rises evenly, and where it
//! branches, the grades balance as the currents in a network of resistors do: the height of a joint
//! is the mean of its neighbours, weighted by the inverse of their distances. A branch that leads to
//! no other set height is level.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_shared_kernel::api::Length;

use crate::grade::Grade;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::plan::TrackPlan;

/// The most neighbours that a joint may get while the others are worked out. No track on a layout
/// comes near it; a damaged file could, and would take hours.
const MOST_NEIGHBOURS: usize = 200;
/// The most links between neighbours that are made while the joints of a plan are worked out. A joint
/// on a line takes one and a joint at a turnout three.
const MOST_LINKS: usize = 1_000_000;
/// The length that shorter track counts as, in millimetres.
const SHORTEST: f64 = 1e-3;

/// The height of the ends of a plan, as far as the set heights tell it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heights {
    heights: BTreeMap<EndpointRef, Length>,
}

/// The rise of the track on the way between two ends of a piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rise {
    /// The end where the way begins and the one where it ends.
    pub ends: [EndpointIndex; 2],
    /// The grade in this direction.
    pub grade: Grade,
}

impl Heights {
    /// The height of an end, or `None` if no set height tells it.
    #[must_use]
    pub fn at(&self, end: EndpointRef) -> Option<Length> {
        self.heights.get(&end).copied()
    }

    /// Whether no height is known.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.heights.is_empty()
    }

    /// The grade of each way between two ends of `piece`, each once.
    #[must_use]
    pub fn rises(&self, piece: &Piece) -> Vec<Rise> {
        let end = |index| EndpointRef {
            piece: piece.id,
            index,
        };
        let rises = ways(piece).into_iter().filter_map(|(ends, length)| {
            let [from, to] = ends.map(|index| self.at(end(index)));
            let grade = Grade::of(to? - from?, length)?;
            Some(Rise { ends, grade })
        });
        rises.collect()
    }
}

impl TrackPlan {
    /// The height of every end that the set heights tell.
    #[must_use]
    pub fn heights(&self) -> Heights {
        if self.pieces().all(|piece| piece.heights.is_empty()) {
            return Heights::default();
        }
        let mut network = Network::default();
        let mut places = BTreeMap::new();
        for piece in self.pieces() {
            for (index, _) in piece.endpoints() {
                let end = EndpointRef {
                    piece: piece.id,
                    index,
                };
                let set = piece.heights.get(&index).copied();
                let partner = self.connected(end);
                let place = partner.and_then(|partner| {
                    let place: usize = *places.get(&partner)?;
                    network.takes(place, set).then_some(place)
                });
                places.insert(end, place.unwrap_or_else(|| network.add(set)));
            }
        }
        for piece in self.pieces() {
            for (ends, length) in ways(piece) {
                let [one, other] = ends.map(|index| {
                    let piece = piece.id;
                    places.get(&EndpointRef { piece, index }).copied()
                });
                if let Some((one, other)) = one.zip(other) {
                    network.link(one, other, length);
                }
            }
        }
        let known = network.solved(MOST_LINKS);
        let heights = places.into_iter().filter_map(|(end, place)| {
            let height = known.get(place).copied().flatten()?;
            Some((end, Length::from_millimetres(height)))
        });
        Heights {
            heights: heights.collect(),
        }
    }
}

/// The ways between two ends of a piece, each once with its shortest length.
fn ways(piece: &Piece) -> BTreeMap<[EndpointIndex; 2], Length> {
    let mut ways = BTreeMap::new();
    let geometry = piece.geometry.as_deref();
    for route in geometry.into_iter().flat_map(TrackGeometry::routes) {
        let Some((from, to)) = route.from().zip(route.to()) else {
            continue;
        };
        let length = route.length();
        let shortest = ways.entry([from.min(to), from.max(to)]).or_insert(length);
        if length < *shortest {
            *shortest = length;
        }
    }
    ways
}

/// Joints that track links to each other.
#[derive(Debug, Default)]
struct Network {
    /// The height of each joint in millimetres, if it is set.
    set: Vec<Option<f64>>,
    /// For each joint its neighbours, each with the inverse of the distance.
    links: Vec<BTreeMap<usize, f64>>,
}

impl Network {
    fn add(&mut self, set: Option<Length>) -> usize {
        self.set.push(set.map(Length::millimetres));
        self.links.push(BTreeMap::new());
        self.set.len() - 1
    }

    /// Lets the joint at `place` have the height `set` too; `false` if it has another one, so that
    /// the track has a step there.
    fn takes(&mut self, place: usize, set: Option<Length>) -> bool {
        let Some(held) = self.set.get_mut(place) else {
            return false;
        };
        match (*held, set.map(Length::millimetres)) {
            (Some(held), Some(set)) => held.total_cmp(&set).is_eq(),
            (None, Some(set)) => {
                *held = Some(set);
                true
            }
            (_, None) => true,
        }
    }

    fn link(&mut self, one: usize, other: usize, length: Length) {
        if one != other {
            self.strengthen(one, other, length.millimetres().max(SHORTEST).recip());
        }
    }

    fn strengthen(&mut self, one: usize, other: usize, weight: f64) {
        for (from, to) in [(one, other), (other, one)] {
            if let Some(links) = self.links.get_mut(from) {
                *links.entry(to).or_default() += weight;
            }
        }
    }

    fn degree(&self, place: usize) -> usize {
        self.links.get(place).map_or(0, BTreeMap::len)
    }

    /// The height of every joint in millimetres.
    ///
    /// Joints without a set height are taken out one after the other, the one with the fewest
    /// neighbours first, and each leaves links between its neighbours that have the same effect. Once
    /// that takes more than `most_links`, the joints that are left and those whose height follows from
    /// them have none.
    fn solved(mut self, most_links: usize) -> Vec<Option<f64>> {
        let mut links_left = most_links;
        let open = (0..self.set.len()).filter(|place| self.set.get(*place) == Some(&None));
        let mut open: BTreeSet<(usize, usize)> =
            open.map(|place| (self.degree(place), place)).collect();
        let mut taken = Vec::with_capacity(open.len());
        while let Some((degree, place)) = open.pop_first() {
            if degree > MOST_NEIGHBOURS {
                break;
            }
            let needed = degree * degree.saturating_sub(1) / 2;
            let Some(left) = links_left.checked_sub(needed) else {
                break;
            };
            links_left = left;
            let links = self.links.get_mut(place).map(std::mem::take);
            let links: Vec<_> = links.unwrap_or_default().into_iter().collect();
            let total: f64 = links.iter().map(|(_, weight)| weight).sum();
            for (next, _) in &links {
                open.remove(&(self.degree(*next), *next));
                if let Some(back) = self.links.get_mut(*next) {
                    back.remove(&place);
                }
            }
            for (number, (one, weight)) in links.iter().enumerate() {
                for (other, second) in links.iter().skip(number + 1) {
                    self.strengthen(*one, *other, weight * second / total);
                }
            }
            for (next, _) in &links {
                if self.set.get(*next) == Some(&None) {
                    open.insert((self.degree(*next), *next));
                }
            }
            taken.push((place, links, total));
        }
        let mut heights = self.set;
        for (place, links, total) in taken.into_iter().rev() {
            let shares = links.iter().map(|(next, weight)| {
                let height = heights.get(*next).copied().flatten()?;
                Some(height * weight)
            });
            let height = shares.sum::<Option<f64>>().map(|sum| sum / total);
            if let Some(held) = heights.get_mut(place) {
                *held = height.filter(|height| height.is_finite());
            }
        }
        heights
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use spwk_shared_kernel::api::ObjectId;

    use super::*;
    use crate::test_track::after;
    use crate::test_track::fork;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::mm;

    fn end(piece: u64, index: usize) -> EndpointRef {
        EndpointRef {
            piece: id(piece),
            index: EndpointIndex(index),
        }
    }

    fn with_height(plan: &TrackPlan, end: EndpointRef, height: f64) -> TrackPlan {
        after(plan, &plan.set_height(end, Some(mm(height))).unwrap())
    }

    fn close(height: Option<Length>, expected: f64) -> bool {
        height.is_some_and(|height| (height - mm(expected)).abs() < mm(1e-6))
    }

    #[test]
    fn a_plan_without_a_set_height_has_none() {
        let heights = line_of(3).heights();
        assert!(heights.is_empty());
        assert_eq!(heights.at(end(1, 0)), None);
    }

    #[test]
    fn the_track_rises_evenly_between_two_set_heights() {
        let plan = with_height(&line_of(4), end(1, 0), 0.0);
        let plan = with_height(&plan, end(4, 1), 10.0);
        let heights = plan.heights();
        for (piece, height) in [(1, 2.5), (2, 5.0), (3, 7.5), (4, 10.0)] {
            assert!(close(heights.at(end(piece, 1)), height), "{piece}");
        }
        let rises = heights.rises(plan.piece(id(2)).unwrap());
        assert_eq!(rises.len(), 1);
        assert!((rises[0].grade.percent() - 2.5).abs() < 1e-9);
    }

    #[test]
    fn track_that_leads_to_no_other_set_height_is_level() {
        let plan = with_height(&line_of(3), end(2, 0), 40.0);
        let heights = plan.heights();
        for place in [end(1, 0), end(1, 1), end(3, 1)] {
            assert!(close(heights.at(place), 40.0), "{place:?}");
        }
    }

    #[test]
    fn track_that_is_not_joined_to_a_set_height_has_none() {
        let plan = with_height(&line_of(3), end(1, 0), 40.0);
        let edit = plan.disconnect(end(2, 0)).unwrap();
        let heights = after(&plan, &edit).heights();
        assert!(close(heights.at(end(1, 1)), 40.0));
        assert_eq!(heights.at(end(2, 0)), None);
    }

    #[test]
    fn a_branch_without_a_set_height_takes_that_of_the_turnout() {
        let plan = with_height(&fork(), end(1, 0), 0.0);
        let plan = with_height(&plan, end(3, 1), 40.0);
        let heights = plan.heights();
        // The straight way measures 100, 200 and 100 mm.
        assert!(close(heights.at(end(2, 0)), 10.0));
        assert!(close(heights.at(end(4, 1)), 10.0));
    }

    #[test]
    fn heights_are_worked_out_while_there_are_links_left() {
        const SIDE: usize = 12;
        const COUNT: usize = SIDE * SIDE;
        let solved = |most_links| {
            // A square grid of joints, where the corners at its two ends have a set height.
            let mut network = Network::default();
            for place in 0..COUNT {
                let is_set = place == 0 || place + 1 == COUNT;
                network.add(is_set.then_some(mm(10.0)));
            }
            for place in 0..COUNT {
                if (place + 1) % SIDE != 0 {
                    network.link(place, place + 1, mm(100.0));
                }
                if place + SIDE < COUNT {
                    network.link(place, place + SIDE, mm(100.0));
                }
            }
            network.solved(most_links).iter().flatten().count()
        };
        assert_eq!(solved(MOST_LINKS), COUNT);
        assert_eq!(solved(COUNT), 2);
    }

    #[test]
    fn two_heights_at_one_joint_are_a_step() {
        let plan = line_of(2);
        let apart = after(&plan, &plan.disconnect(end(1, 1)).unwrap());
        let apart = with_height(&with_height(&apart, end(1, 1), 5.0), end(2, 0), 8.0);
        let joined = apart
            .connect(
                end(1, 1),
                end(2, 0),
                crate::connecting::Tolerance::default(),
            )
            .unwrap();
        let heights = after(&apart, &joined).heights();
        assert!(close(heights.at(end(1, 1)), 5.0));
        assert!(close(heights.at(end(2, 0)), 8.0));
        assert!(close(heights.at(end(2, 1)), 8.0));
    }

    proptest! {
        #[test]
        fn a_height_lies_between_the_set_ones(
            count in 2_u32..12,
            set in proptest::collection::vec((1_u64..12, 0_usize..2, -50.0..200.0), 1..5),
        ) {
            let mut plan = line_of(count);
            let last = u64::from(count);
            for (piece, index, height) in &set {
                plan = with_height(&plan, end((*piece).min(last), *index), *height);
            }
            let heights = plan.heights();
            let lowest = set.iter().map(|one| one.2).fold(f64::INFINITY, f64::min);
            let highest = set.iter().map(|one| one.2).fold(f64::NEG_INFINITY, f64::max);
            for piece in plan.pieces().map(|piece| piece.id).collect::<Vec<ObjectId>>() {
                for index in [0, 1].map(EndpointIndex) {
                    let height = heights.at(EndpointRef { piece, index }).unwrap();
                    prop_assert!(height.millimetres() >= lowest - 1e-6);
                    prop_assert!(height.millimetres() <= highest + 1e-6);
                }
            }
        }
    }
}
