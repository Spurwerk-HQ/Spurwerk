// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Following the track from piece to piece (R-TRK-20).

use std::collections::BTreeSet;
use std::iter;

use spwk_catalogue::api::ArticleId;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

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

impl TrackPlan {
    /// Every piece that is joined to one of `pieces`, directly or through others, and these pieces
    /// themselves.
    #[must_use]
    pub fn connected_track(
        &self,
        pieces: impl IntoIterator<Item = ObjectId>,
    ) -> BTreeSet<ObjectId> {
        self.reached(pieces, |_| true)
    }

    /// `pieces` as groups, each of which is joined within itself but to no other one. A drawing
    /// object is a group of its own.
    #[must_use]
    pub fn groups(&self, pieces: &BTreeSet<ObjectId>) -> Vec<BTreeSet<ObjectId>> {
        let mut rest = pieces.clone();
        let mut groups = Vec::new();
        while let Some(first) = rest.pop_first() {
            let mut group = self.reached([first], |piece| pieces.contains(&piece.id));
            group.retain(|id| pieces.contains(id));
            for id in &group {
                rest.remove(id);
            }
            if self.drawing(first).is_some() {
                group.insert(first);
            }
            if !group.is_empty() {
                groups.push(group);
            }
        }
        groups
    }

    /// The runs of plain track around `pieces` up to the next turnouts, which are not part of them.
    #[must_use]
    pub fn run(&self, pieces: impl IntoIterator<Item = ObjectId>) -> BTreeSet<ObjectId> {
        self.reached(pieces, |next| !is_branching(next))
    }

    /// Every piece of these articles.
    #[must_use]
    pub fn pieces_of(&self, articles: &BTreeSet<ArticleId>) -> BTreeSet<ObjectId> {
        self.pieces()
            .filter(|piece| {
                let article = piece.source.article();
                article.is_some_and(|article| articles.contains(&article))
            })
            .map(|piece| piece.id)
            .collect()
    }

    /// The shortest way between two pieces that a train can take without turning back, or `None` if
    /// there is none.
    #[must_use]
    pub fn journey(&self, from: ObjectId, to: ObjectId) -> Option<Journey> {
        let starts = self.connections_of(from);
        let found = self.shortest(starts.map(|(_, entry)| (entry, Length::ZERO)), |entry| {
            (entry.piece == to).then_some(Length::ZERO)
        })?;
        let passed = found.entries.iter().map(|entry| entry.piece);
        Some(Journey {
            pieces: iter::once(from).chain(passed).collect(),
            length: found.length,
        })
    }
    pub(crate) fn reached(
        &self,
        pieces: impl IntoIterator<Item = ObjectId>,
        may_pass: impl Fn(&Piece) -> bool,
    ) -> BTreeSet<ObjectId> {
        let known = pieces.into_iter().filter(|id| self.piece(*id).is_some());
        let mut open: Vec<_> = known.collect();
        let mut reached: BTreeSet<_> = open.iter().copied().collect();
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
    use crate::test_track::oval;

    #[test]
    fn a_run_ends_before_a_turnout() {
        let plan = fork();
        assert_eq!(plan.run([id(1)]), BTreeSet::from([id(1)]));
        assert_eq!(plan.connected_track([id(1)]).len(), 4);
        assert_eq!(line_of(5).run([id(3)]).len(), 5);
        assert!(plan.connected_track([id(77)]).is_empty());
    }

    #[test]
    fn the_journey_passes_the_turnout_on_its_diverging_track() {
        let journey = fork().journey(id(1), id(4)).unwrap();
        assert_eq!(journey.pieces, [id(1), id(2), id(4)]);
        let expected = 600.0_f64.mul_add(15.0_f64.to_radians(), 20.0);
        assert!((journey.length.millimetres() - expected).abs() < 1e-6);
    }

    #[test]
    fn on_a_loop_the_shorter_side_is_the_way() {
        let plan = oval(&[300.0, 200.0]);
        // The two straights, and then the free half circle, the way back and the other half circle.
        let journey = plan.journey(id(1), id(3)).unwrap();
        assert_eq!(journey.pieces, [id(1), id(2), id(3)]);
        let journey = plan.journey(id(2), id(5)).unwrap();
        assert_eq!(journey.pieces, [id(2), id(1), id(5)]);
        assert_eq!(plan.run([id(1)]).len(), 5);
        assert_eq!(plan.connected_track([id(4)]).len(), 5);
    }

    /// Both tracks behind the points lead to the turnout, but a train would have to turn back.
    #[test]
    fn no_journey_turns_back_in_a_turnout() {
        assert_eq!(fork().journey(id(3), id(4)), None);
    }

    #[test]
    fn pieces_that_are_joined_only_through_others_are_apart() {
        let plan = line_of(5);
        let groups = plan.groups(&BTreeSet::from([id(1), id(2), id(4), id(77)]));
        assert_eq!(groups, [[id(1), id(2)].into(), [id(4)].into()]);
    }
}
