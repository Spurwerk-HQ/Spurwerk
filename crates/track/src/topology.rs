// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Following the track from piece to piece (R-TRK-20).

use std::cmp::Ordering;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::BinaryHeap;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Route;
use spwk_catalogue::api::TrackGeometry;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::plan::TrackPlan;

/// The way from one piece to another along the track.
#[derive(Clone, Debug, PartialEq)]
pub struct Journey {
    /// The pieces in the order in which the way passes them, both ends included.
    pub pieces: Vec<ObjectId>,
    /// The length of the way between the two pieces, neither of them included.
    pub length: Length,
}

/// A length that orders the search; no way has an undefined one.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Way(Length);

impl Eq for Way {}

impl PartialOrd for Way {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Way {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl TrackPlan {
    /// Every piece that is joined to `piece`, directly or through others, and the piece itself.
    #[must_use]
    pub fn connected_track(&self, piece: ObjectId) -> BTreeSet<ObjectId> {
        self.reached(piece, |_| true)
    }

    /// The run of plain track around `piece` up to the next turnouts, which are not part of it.
    #[must_use]
    pub fn run(&self, piece: ObjectId) -> BTreeSet<ObjectId> {
        self.reached(piece, |next| !is_branching(next))
    }

    /// Every piece of an article.
    #[must_use]
    pub fn pieces_of(&self, article: ArticleId) -> BTreeSet<ObjectId> {
        self.pieces()
            .filter(|piece| piece.source.article() == Some(article))
            .map(|piece| piece.id)
            .collect()
    }

    /// The shortest way between two pieces that a train can take without turning back, or `None` if
    /// there is none.
    #[must_use]
    pub fn journey(&self, from: ObjectId, to: ObjectId) -> Option<Journey> {
        // A state is the endpoint at which the way enters a piece.
        let mut shortest: BTreeMap<EndpointRef, Way> = BTreeMap::new();
        let mut before: BTreeMap<EndpointRef, EndpointRef> = BTreeMap::new();
        let mut open: BinaryHeap<Reverse<(Way, EndpointRef)>> = BinaryHeap::new();
        for (_, entry) in self.connections_of(from) {
            shortest.insert(entry, Way(Length::ZERO));
            open.push(Reverse((Way(Length::ZERO), entry)));
        }
        while let Some(Reverse((way, entry))) = open.pop() {
            if entry.piece == to {
                return Some(traced(from, entry, way.0, &before));
            }
            if shortest.get(&entry).is_some_and(|known| *known < way) {
                continue;
            }
            for (exit, length) in self.exits(entry) {
                let Some(next) = self.connected(exit) else {
                    continue;
                };
                let further = Way(way.0 + length);
                if shortest.get(&next).is_none_or(|known| further < *known) {
                    shortest.insert(next, further);
                    before.insert(next, entry);
                    open.push(Reverse((further, next)));
                }
            }
        }
        None
    }

    /// The endpoints that the ways from `entry` lead to, each with its length.
    fn exits(&self, entry: EndpointRef) -> Vec<(EndpointRef, Length)> {
        let geometry = self
            .piece(entry.piece)
            .and_then(|piece| piece.geometry.as_deref());
        let routes = geometry.into_iter().flat_map(TrackGeometry::routes);
        routes
            .filter_map(|route| {
                let exit = opposite(route, entry)?;
                Some((exit, route.length()))
            })
            .collect()
    }

    fn reached(&self, piece: ObjectId, may_pass: impl Fn(&Piece) -> bool) -> BTreeSet<ObjectId> {
        let mut reached = BTreeSet::new();
        let mut open = Vec::new();
        if self.piece(piece).is_some() {
            reached.insert(piece);
            open.push(piece);
        }
        while let Some(piece) = open.pop() {
            for (_, next) in self.connections_of(piece) {
                let is_passed = self.piece(next.piece).is_some_and(|next| may_pass(next));
                if is_passed && reached.insert(next.piece) {
                    open.push(next.piece);
                }
            }
        }
        reached
    }
}

fn traced(
    from: ObjectId,
    entry: EndpointRef,
    length: Length,
    before: &BTreeMap<EndpointRef, EndpointRef>,
) -> Journey {
    let mut pieces = vec![entry.piece];
    let mut at = entry;
    while let Some(previous) = before.get(&at) {
        pieces.push(previous.piece);
        at = *previous;
    }
    pieces.push(from);
    pieces.reverse();
    Journey { pieces, length }
}

fn opposite(route: &Route, entry: EndpointRef) -> Option<EndpointRef> {
    let (from, to) = (route.from()?, route.to()?);
    let index = if from == entry.index {
        to
    } else if to == entry.index {
        from
    } else {
        return None;
    };
    Some(EndpointRef {
        piece: entry.piece,
        index,
    })
}

/// Whether a piece has more than one way.
fn is_branching(piece: &Piece) -> bool {
    piece
        .geometry
        .as_deref()
        .is_some_and(|geometry| geometry.routes().nth(1).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_track::fork;
    use crate::test_track::id;
    use crate::test_track::line_of;

    #[test]
    fn a_run_ends_before_a_turnout() {
        let plan = fork();
        assert_eq!(plan.run(id(1)), BTreeSet::from([id(1)]));
        assert_eq!(plan.connected_track(id(1)).len(), 4);
        assert_eq!(line_of(5).run(id(3)).len(), 5);
        assert!(plan.connected_track(id(77)).is_empty());
    }

    #[test]
    fn the_journey_passes_the_turnout_on_its_diverging_track() {
        let journey = fork().journey(id(1), id(4)).unwrap();
        assert_eq!(journey.pieces, [id(1), id(2), id(4)]);
        let expected = 600.0_f64.mul_add(15.0_f64.to_radians(), 20.0);
        assert!((journey.length.millimetres() - expected).abs() < 1e-6);
    }

    /// Both tracks behind the points lead to the turnout, but a train would have to turn back.
    #[test]
    fn no_journey_turns_back_in_a_turnout() {
        assert_eq!(fork().journey(id(3), id(4)), None);
    }
}
