// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What is known of a piece whose article is missing (R-LIB-6).

use glam::DVec2;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::plan::TrackPlan;

/// The place of a piece without a known shape.
#[derive(Clone, Debug, PartialEq)]
pub struct StandIn {
    /// The origin of its article on the plan.
    pub place: DVec2,
    /// Where its joints lie. A joint with another piece without a shape is taken to lie halfway to
    /// that one.
    pub joints: Vec<DVec2>,
}

impl TrackPlan {
    /// What stands in for a piece without a known shape; `None` for every other piece.
    #[must_use]
    pub fn stand_in(&self, id: ObjectId) -> Option<StandIn> {
        let piece = self.piece(id).filter(|piece| piece.geometry.is_none())?;
        let place = origin(piece);
        let joints = self.connections_of(id);
        let joints = joints.filter_map(|(_, partner)| self.joint_with(place, partner));
        Some(StandIn {
            place,
            joints: joints.collect(),
        })
    }

    fn joint_with(&self, place: DVec2, partner: EndpointRef) -> Option<DVec2> {
        if let Some(end) = self.endpoint(partner) {
            return Some(end.position);
        }
        Some(place.midpoint(origin(self.piece(partner.piece)?)))
    }
}

fn origin(piece: &Piece) -> DVec2 {
    piece.placement.point(DVec2::ZERO)
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::connection::Connection;
    use crate::test_track::id;
    use crate::test_track::line_of;

    #[test]
    fn a_missing_piece_reaches_from_its_place_to_its_joints() {
        let whole = line_of(4);
        assert_eq!(whole.stand_in(id(1)), None);
        let pieces = whole.pieces().map(|piece| {
            let mut piece = Piece::clone(piece);
            if [id(2), id(3)].contains(&piece.id) {
                let start = piece.start().position;
                piece.placement = Placement::new(start, Angle::ZERO);
                piece.geometry = None;
            }
            piece
        });
        let connections: Vec<Connection> = whole.connections().collect();
        let plan = TrackPlan::from_parts(whole.layers().to_vec(), pieces, connections).unwrap();
        let along = |place: f64, joints: [f64; 2]| StandIn {
            place: DVec2::X * place,
            joints: joints.map(|joint| DVec2::X * joint).to_vec(),
        };
        assert_eq!(plan.stand_in(id(2)), Some(along(100.0, [100.0, 150.0])));
        assert_eq!(plan.stand_in(id(3)), Some(along(200.0, [150.0, 300.0])));
    }
}
