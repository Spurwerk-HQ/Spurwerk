// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The ways through a piece as edges of the topology (R-TRK-20).

use spwk_catalogue::api::Route;
use spwk_catalogue::api::TrackGeometry;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::EndpointRef;
use crate::plan::TrackPlan;

/// A way from one endpoint of a piece to another, an edge between two nodes of the topology.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    /// The endpoints that it joins.
    pub ends: [EndpointRef; 2],
    /// The length along the way.
    pub length: Length,
    /// The names of the positions of the moving parts in which the way is open.
    pub positions: Vec<String>,
}

impl Passage {
    /// The other end of the way, or `None` if `end` is not one of its ends.
    #[must_use]
    pub fn opposite(&self, end: EndpointRef) -> Option<EndpointRef> {
        let [from, to] = self.ends;
        if end == from {
            Some(to)
        } else if end == to {
            Some(from)
        } else {
            None
        }
    }
}

impl TrackPlan {
    /// The ways through a piece from one endpoint to another, each once although it may be open in
    /// several positions.
    #[must_use]
    pub fn passages(&self, piece: ObjectId) -> Vec<Passage> {
        let geometry = self
            .piece(piece)
            .and_then(|piece| piece.geometry.as_deref());
        let positions = geometry.into_iter().flat_map(TrackGeometry::positions);
        let mut known: Vec<(&Route, Passage)> = Vec::new();
        for position in positions {
            for route in &position.routes {
                let same = known.iter_mut().find(|(other, _)| *other == route);
                if let Some((_, passage)) = same {
                    passage.positions.push(position.name.clone());
                } else if let (Some(from), Some(to)) = (route.from(), route.to()) {
                    let passage = Passage {
                        ends: [from, to].map(|index| EndpointRef { piece, index }),
                        length: route.length(),
                        positions: vec![position.name.clone()],
                    };
                    known.push((route, passage));
                }
            }
        }
        known.into_iter().map(|(_, passage)| passage).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use glam::DVec2;
    use proptest::prelude::*;
    use spwk_catalogue::api::EndpointIndex;
    use spwk_catalogue::api::Measures;
    use spwk_catalogue::api::SlipKind;
    use spwk_catalogue::api::Value;
    use spwk_geometry::api::Curve;
    use spwk_geometry::api::Placement;
    use spwk_geometry::api::Pose;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::piece::Source;
    use crate::placing::NewPiece;
    use crate::test_track::fork;
    use crate::test_track::id;

    fn mm(value: f64) -> Value<Length> {
        Value::plain(Length::from_millimetres(value))
    }

    fn placed(pieces: Vec<NewPiece>) -> TrackPlan {
        let mut plan = TrackPlan::default();
        let edit = plan.place(pieces, id(1), Tolerance::default()).unwrap();
        plan.apply(&edit);
        plan
    }

    fn piece(geometry: TrackGeometry) -> NewPiece {
        NewPiece {
            source: Source::Free,
            geometry: Arc::new(geometry),
            placement: Placement::IDENTITY,
            layer: TrackPlan::default().layers()[0].id,
            imported_as: None,
        }
    }

    fn turntable() -> TrackGeometry {
        let measures = Measures::Turntable {
            diameter: mm(300.0),
            division: Value::plain(Angle::from_degrees(30.0)),
        };
        measures.geometry().unwrap()
    }

    #[test]
    fn each_way_names_the_position_that_opens_it() {
        let passages = fork().passages(id(2));
        let found: Vec<_> = passages
            .iter()
            .map(|way| (way.ends.map(|end| end.index.0), way.positions.join(" ")))
            .collect();
        let expected = [([0, 1], "straight"), ([0, 2], "diverging")];
        assert_eq!(found, expected.map(|(ends, name)| (ends, name.to_owned())));
        assert_eq!(fork().passages(id(77)), []);
    }

    #[test]
    fn a_slip_has_an_edge_for_each_track_and_each_curve() {
        let slip = Measures::Slip {
            kind: SlipKind::Double,
            length: mm(200.0),
            angle: Value::plain(Angle::from_degrees(15.0)),
            radius: mm(500.0),
        };
        let plan = placed(vec![piece(slip.geometry().unwrap())]);
        let passages = plan.passages(id(1));
        assert_eq!(passages.len(), 4);
        assert!(passages.iter().all(|passage| passage.positions.len() == 1));
    }

    /// Track joins a turntable at every exit, and each is one node of the topology.
    #[test]
    fn every_exit_of_a_turntable_connects() {
        let table = turntable();
        let ends = table.endpoints().to_vec();
        let stub = |end: &Pose| {
            let curve = Curve::straight(*end, Length::from_millimetres(80.0)).unwrap();
            piece(TrackGeometry::of_curve(curve))
        };
        let mut pieces = vec![piece(table)];
        pieces.extend(ends.iter().map(stub));
        let plan = placed(pieces);
        assert_eq!(ends.len(), 12);
        assert_eq!(plan.connections_of(id(1)).count(), 12);
        // A stub leads over the bridge only to the one that faces it.
        let journey = plan.journey(id(2), id(3)).unwrap();
        assert_eq!(journey.pieces, [id(2), id(1), id(3)]);
        assert_eq!(plan.journey(id(2), id(4)), None);
    }

    proptest! {
        /// One node per connection, one edge per way.
        #[test]
        fn the_topology_has_each_part_once(lengths in prop::collection::vec(20.0..300.0, 1..12)) {
            let mut at = Pose::new(DVec2::ZERO, Angle::ZERO);
            let mut pieces = Vec::new();
            for length in &lengths {
                let curve = Curve::straight(at, Length::from_millimetres(*length)).unwrap();
                at = curve.end();
                pieces.push(piece(TrackGeometry::of_curve(curve)));
            }
            let plan = placed(pieces);
            let connections: Vec<_> = plan.connections().collect();
            prop_assert_eq!(connections.len(), lengths.len() - 1);
            let joined: BTreeSet<EndpointRef> =
                connections.iter().flat_map(|connection| connection.ends()).collect();
            prop_assert_eq!(joined.len(), 2 * connections.len());
            for (piece, length) in plan.pieces().zip(&lengths) {
                let passages = plan.passages(piece.id);
                prop_assert_eq!(passages.len(), 1);
                let ends = [0, 1].map(|index| EndpointRef {
                    piece: piece.id,
                    index: EndpointIndex(index),
                });
                prop_assert_eq!(passages[0].ends, ends);
                prop_assert!((passages[0].length.millimetres() - length).abs() < 1e-6);
            }
        }
    }
}
