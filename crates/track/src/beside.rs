// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Track that runs parallel to other track (R-TRK-3).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_catalogue::api::Route;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::Piece;
use crate::plan::TrackPlan;

/// How far the parallel of a curve without a constant radius may stray, below what a joint allows.
const PRECISION: Length = Length::from_millimetres(0.1);

/// Where parallel track lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beside {
    /// The side of the given track, seen from the beginning of its lead.
    pub side: Side,
    /// The distance between the centres of neighbouring tracks.
    pub distance: Length,
    /// How many parallel tracks lie next to each other.
    pub count: u32,
}

/// Whether a piece leads the same way as the lead of its track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Heading {
    Along,
    Against,
}

impl Heading {
    const fn opposite(self) -> Self {
        match self {
            Self::Along => Self::Against,
            Self::Against => Self::Along,
        }
    }
}

impl TrackPlan {
    /// The curves of the tracks beside `pieces`, leaving out turnouts and other pieces without a
    /// single way.
    ///
    /// `lead` is the piece that says which side is which, also for track that is not joined to it:
    /// that counts as leading to where its own first piece leads most nearly the same way.
    ///
    /// # Errors
    ///
    /// The error says that a parallel lies beyond the centre of a curve.
    pub fn beside(
        &self,
        pieces: &BTreeSet<ObjectId>,
        lead: ObjectId,
        beside: Beside,
    ) -> Result<Vec<Curve>, GeometryError> {
        let known = pieces.iter().filter_map(|id| self.piece(*id));
        let plain = known.filter_map(|piece| Some((piece.id, (&**piece, piece.only_way()?))));
        let plain: BTreeMap<_, _> = plain.collect();
        let direction = self.piece(lead).map(|piece| piece.start().tangent());
        let mut curves = Vec::new();
        for group in self.groups(&plain.keys().copied().collect()) {
            let first = if group.contains(&lead) {
                Some(lead)
            } else {
                group.first().copied()
            };
            let Some(first) = first else { continue };
            let start = plain.get(&first).and_then(|(piece, way)| {
                let curve = way.curves().first()?;
                Some(curve.placed(piece.placement).start().tangent())
            });
            let is_against = start
                .zip(direction)
                .is_some_and(|(own, wanted)| own.dot(wanted) < 0.0);
            let heading = if is_against {
                Heading::Against
            } else {
                Heading::Along
            };
            for (id, heading) in self.headings(first, heading, &plain) {
                let Some((piece, way)) = plain.get(&id) else {
                    continue;
                };
                let sign = match heading {
                    Heading::Along => beside.side.sign(),
                    Heading::Against => -beside.side.sign(),
                };
                for track in 1..=beside.count {
                    let distance = beside.distance * (sign * f64::from(track));
                    for curve in way.curves() {
                        let curve = curve.placed(piece.placement);
                        curves.extend(curve.parallel(distance, PRECISION)?);
                    }
                }
            }
        }
        Ok(curves)
    }

    /// How every one of `pieces` that hangs together with `first` leads.
    fn headings(
        &self,
        first: ObjectId,
        heading: Heading,
        pieces: &BTreeMap<ObjectId, (&Piece, &Route)>,
    ) -> BTreeMap<ObjectId, Heading> {
        let mut headings = BTreeMap::from([(first, heading)]);
        let mut open = vec![(first, heading)];
        while let Some((id, heading)) = open.pop() {
            for (own, other) in self.connections_of(id) {
                let ways = pieces.get(&id).zip(pieces.get(&other.piece));
                let Some(((_, own_way), (_, other_way))) = ways else {
                    continue;
                };
                if headings.contains_key(&other.piece) {
                    continue;
                }
                let begins = [
                    own_way.from() == Some(own.index),
                    other_way.from() == Some(other.index),
                ];
                let next = if begins == [true, true] || begins == [false, false] {
                    heading.opposite()
                } else {
                    heading
                };
                headings.insert(other.piece, next);
                open.push((other.piece, next));
            }
        }
        headings
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::Pose;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::placing::NewPiece;
    use crate::test_track::fork;
    use crate::test_track::id;

    fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    /// Two joined straights that lead towards each other, and one apart that leads back.
    fn towards_each_other() -> TrackPlan {
        let plan = TrackPlan::default();
        let layer = plan.layers()[0].id;
        let ways = [(0.0, 100.0, 0.0), (200.0, 100.0, 0.0), (100.0, 0.0, 500.0)];
        let pieces = ways.map(|(from, to, y)| {
            let curve = Curve::between(DVec2::new(from, y), DVec2::new(to, y)).unwrap();
            NewPiece::free(curve, layer)
        });
        let edit = plan.place(pieces, id(1), Tolerance::default()).unwrap();
        let mut placed = plan.clone();
        placed.apply(&edit);
        placed
    }

    #[test]
    fn all_track_goes_to_the_same_side_and_stays_joined() {
        let plan = towards_each_other();
        let beside = Beside {
            side: Side::Left,
            distance: mm(46.0),
            count: 2,
        };
        let pieces = [id(1), id(2), id(3)].into();
        let curves = plan.beside(&pieces, id(1), beside).unwrap();
        let mut heights: Vec<_> = curves
            .iter()
            .map(|curve| curve.start().position.y)
            .collect();
        heights.sort_by(f64::total_cmp);
        assert_eq!(heights, [46.0, 46.0, 92.0, 92.0, 546.0, 592.0]);

        let layer = plan.layers()[0].id;
        let new = curves.iter().map(|curve| NewPiece::free(*curve, layer));
        let edit = plan.place(new, id(10), Tolerance::default()).unwrap();
        let mut plan = plan;
        plan.apply(&edit);
        assert_eq!(plan.connections().count(), 3);
    }

    #[test]
    fn turnouts_are_left_out_and_no_track_lies_beyond_a_centre() {
        let plan = fork();
        let beside = |distance| Beside {
            side: Side::Right,
            distance: mm(distance),
            count: 1,
        };
        let all = (1..=4).map(id).collect();
        assert_eq!(plan.beside(&all, id(1), beside(46.0)).unwrap().len(), 3);

        let layer = plan.layers()[0].id;
        let start = Pose::new(DVec2::new(0.0, 900.0), Angle::ZERO);
        let arc = Curve::arc(start, mm(300.0), Side::Right, Angle::from_degrees(30.0)).unwrap();
        let new = [NewPiece::free(arc, layer)];
        let edit = plan.place(new, id(10), Tolerance::default()).unwrap();
        let mut plan = plan;
        plan.apply(&edit);
        let beyond = plan.beside(&[id(10)].into(), id(10), beside(300.0));
        assert_eq!(beyond, Err(GeometryError::BeyondCentre));
    }
}
