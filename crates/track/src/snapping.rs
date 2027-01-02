// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finding the place where a piece fits.

use std::collections::BTreeSet;

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::EndpointRef;
use crate::plan::TrackPlan;

/// A placement at which an endpoint of a piece joins one of the plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    /// Where the piece goes.
    pub placement: Placement,
    /// The endpoint of the piece that joins.
    pub own: EndpointIndex,
    /// The endpoint of the plan that it joins.
    pub target: EndpointRef,
}

/// A movement of pieces after which an endpoint of them joins one that stays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementSnap {
    /// The movement of the plan that the pieces follow.
    pub movement: Placement,
    /// The endpoint of the pieces that joins.
    pub own: EndpointRef,
    /// The endpoint that it joins.
    pub target: EndpointRef,
}

impl TrackPlan {
    /// The snap for pieces that are moved together by `movement`, or `None` if none of their
    /// endpoints comes within `reach` of an endpoint that stays and is free after the movement.
    #[must_use]
    pub fn snap_movement(
        &self,
        pieces: &BTreeSet<ObjectId>,
        movement: Placement,
        reach: Length,
    ) -> Option<MovementSnap> {
        let (held, staying): (Vec<_>, Vec<_>) = self
            .pieces()
            .flat_map(|piece| {
                let id = piece.id;
                piece
                    .endpoints()
                    .map(move |(index, pose)| (EndpointRef { piece: id, index }, pose))
            })
            .filter(|(end, _)| {
                let partner = self.connected(*end);
                partner.is_none_or(|partner| {
                    pieces.contains(&partner.piece) != pieces.contains(&end.piece)
                })
            })
            .partition(|(end, _)| pieces.contains(&end.piece));
        let held = held.iter().map(|(end, pose)| (*end, movement.pose(*pose)));
        let candidates = held.flat_map(|(own, from)| {
            staying.iter().map(move |(target, at)| {
                (from.position.distance(at.position), own, from, *target, *at)
            })
        });
        let (_, own, from, target, at) = candidates
            .filter(|(distance, ..)| *distance <= reach.millimetres())
            .min_by(|(left, ..), (right, ..)| left.total_cmp(right))?;
        Some(MovementSnap {
            movement: movement.then(Placement::aligning(from, at.reversed())),
            own,
            target,
        })
    }

    /// The snap for a piece held at `placement`, or `None` if no open endpoint of the plan lies
    /// within `reach` of one of its own.
    #[must_use]
    pub fn snap(
        &self,
        geometry: &TrackGeometry,
        placement: Placement,
        reach: Length,
    ) -> Option<Snap> {
        let held: Vec<Pose> = geometry
            .endpoints()
            .iter()
            .map(|endpoint| placement.pose(*endpoint))
            .collect();
        let candidates = self.open_endpoints().flat_map(|(target, at)| {
            held.iter().enumerate().map(move |(own, pose)| {
                let distance = pose.position.distance(at.position);
                (distance, EndpointIndex(own), target, at)
            })
        });
        let (_, own, target, at) = candidates
            .filter(|(distance, ..)| *distance <= reach.millimetres())
            .min_by(|(left, ..), (right, ..)| left.total_cmp(right))?;
        Some(Snap {
            placement: joining(geometry, own, at, placement.is_mirrored())?,
            own,
            target,
        })
    }

    /// The placement at which the endpoint `own` of a piece joins `target`.
    #[must_use]
    pub fn placement_at(
        &self,
        geometry: &TrackGeometry,
        own: EndpointIndex,
        target: EndpointRef,
        is_mirrored: bool,
    ) -> Option<Placement> {
        joining(geometry, own, self.endpoint(target)?, is_mirrored)
    }
}

/// The placement at which the endpoint `own` of a piece joins one that lies at `at`.
pub(crate) fn joining(
    geometry: &TrackGeometry,
    own: EndpointIndex,
    at: Pose,
    is_mirrored: bool,
) -> Option<Placement> {
    let drawn = if is_mirrored {
        Placement::IDENTITY.mirrored()
    } else {
        Placement::IDENTITY
    };
    let endpoint = drawn.pose(geometry.endpoint(own)?);
    Some(drawn.then(Placement::aligning(endpoint, at.reversed())))
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use proptest::prelude::*;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::turnout;

    proptest! {
        #[test]
        fn a_snapped_piece_meets_the_end_it_was_held_at(
            x in -9.0..9.0, y in -9.0..9.0, degrees in -180.0..180.0, is_mirrored in any::<bool>(),
        ) {
            let plan = line_of(3);
            let geometry = turnout();
            let held = Placement::new(DVec2::new(300.0 + x, y), Angle::from_degrees(degrees));
            let held = if is_mirrored { held.mirrored() } else { held };
            let snap = plan.snap(&geometry, held, Length::from_millimetres(15.0)).unwrap();
            prop_assert_eq!(snap.target.piece, id(3));
            prop_assert_eq!(snap.placement.is_mirrored(), is_mirrored);
            let own = snap.placement.pose(geometry.endpoint(snap.own).unwrap());
            let precise = Tolerance {
                gap: Length::from_millimetres(1e-6),
                kink: Angle::from_degrees(1e-6),
            };
            prop_assert!(precise.joins(own, plan.endpoint(snap.target).unwrap()));
        }
    }

    #[test]
    fn moved_pieces_snap_with_their_nearest_end() {
        let plan = line_of(3);
        let moved = BTreeSet::from([id(3)]);
        let reach = Length::from_millimetres(15.0);
        let away = Placement::new(DVec2::new(6.0, 8.0), Angle::ZERO);
        let snap = plan.snap_movement(&moved, away, reach).unwrap();
        assert_eq!((snap.own.piece, snap.target.piece), (id(3), id(2)));
        assert!(snap.movement.offset().length() < 1e-9);

        // The far end of the piece meets the other end of the line.
        let around = Placement::new(DVec2::new(-298.0, 1.0), Angle::ZERO);
        let snap = plan.snap_movement(&moved, around, reach).unwrap();
        assert_eq!(snap.target.piece, id(1));
        assert!(snap.movement.offset().distance(DVec2::new(-300.0, 0.0)) < 1e-9);

        let far = Placement::new(DVec2::new(0.0, 500.0), Angle::ZERO);
        assert_eq!(plan.snap_movement(&moved, far, reach), None);
    }

    #[test]
    fn nothing_snaps_out_of_reach_or_to_a_joined_end() {
        let plan = line_of(3);
        let reach = Length::from_millimetres(15.0);
        let at_joint = Placement::new(DVec2::new(200.0, 1.0), Angle::ZERO);
        assert_eq!(plan.snap(&turnout(), at_joint, reach), None);
    }
}
