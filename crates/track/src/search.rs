// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The search for the shortest way through the topology.

use std::cmp::Ordering;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::BinaryHeap;

use spwk_catalogue::api::TrackGeometry;
use spwk_shared_kernel::api::Length;

use crate::piece::EndpointRef;
use crate::plan::TrackPlan;

/// A way that a train can take without turning back.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Found {
    /// The endpoints at which it enters one piece after the other.
    pub(crate) entries: Vec<EndpointRef>,
    pub(crate) length: Length,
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
    /// The shortest way that begins by entering a piece at one of `starts`, each with the length up
    /// to there, and ends in a piece for whose entry `rest` knows how far it still is.
    pub(crate) fn shortest(
        &self,
        starts: impl IntoIterator<Item = (EndpointRef, Length)>,
        rest: impl Fn(EndpointRef) -> Option<Length>,
    ) -> Option<Found> {
        // A state is the endpoint at which the way enters a piece.
        let mut shortest: BTreeMap<EndpointRef, Way> = BTreeMap::new();
        let mut before: BTreeMap<EndpointRef, EndpointRef> = BTreeMap::new();
        let mut open: BinaryHeap<Reverse<(Way, EndpointRef)>> = BinaryHeap::new();
        let mut best: Option<(Way, EndpointRef)> = None;
        for (entry, length) in starts {
            let way = Way(length);
            if shortest.get(&entry).is_none_or(|known| way < *known) {
                shortest.insert(entry, way);
                open.push(Reverse((way, entry)));
            }
        }
        while let Some(Reverse((way, entry))) = open.pop() {
            if best.is_some_and(|(length, _)| length <= way) {
                break;
            }
            if shortest.get(&entry).is_some_and(|known| *known < way) {
                continue;
            }
            if let Some(rest) = rest(entry) {
                let whole = Way(way.0 + rest);
                if best.is_none_or(|(length, _)| whole < length) {
                    best = Some((whole, entry));
                }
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
        let (Way(length), last) = best?;
        let mut entries = vec![last];
        let mut at = last;
        while let Some(previous) = before.get(&at) {
            entries.push(*previous);
            at = *previous;
        }
        entries.reverse();
        Some(Found { entries, length })
    }

    /// The endpoints that the ways from `entry` lead to, each with its length.
    fn exits(&self, entry: EndpointRef) -> impl Iterator<Item = (EndpointRef, Length)> {
        let piece = self.piece(entry.piece);
        let geometry = piece.and_then(|piece| piece.geometry.as_deref());
        let routes = geometry.into_iter().flat_map(TrackGeometry::routes);
        routes.filter_map(move |route| {
            let index = if route.from() == Some(entry.index) {
                route.to()?
            } else if route.to() == Some(entry.index) {
                route.from()?
            } else {
                return None;
            };
            Some((EndpointRef { index, ..entry }, route.length()))
        })
    }
}
