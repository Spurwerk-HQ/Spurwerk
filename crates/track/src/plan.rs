// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The state of a track plan.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::ObjectId;

use crate::edit::Change;
use crate::edit::Edit;
use crate::layer::Layer;
use crate::piece::Connection;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::piece::Source;
use crate::refusal::Refusal;

/// The track pieces of a layout, their connections and their layers.
///
/// A clone shares its pieces, so a snapshot for another thread is cheap.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackPlan {
    pieces: BTreeMap<ObjectId, Arc<Piece>>,
    /// Each connection from both of its ends.
    connections: BTreeMap<EndpointRef, EndpointRef>,
    layers: Vec<Layer>,
}

impl Default for TrackPlan {
    /// An empty plan with one layer without a name.
    fn default() -> Self {
        Self {
            pieces: BTreeMap::new(),
            connections: BTreeMap::new(),
            layers: vec![Layer::new(ObjectId::FIRST, String::new())],
        }
    }
}

impl TrackPlan {
    /// Puts a plan together from its parts, as a file holds them.
    ///
    /// # Errors
    ///
    /// The error says which part contradicts another.
    pub fn from_parts(
        layers: Vec<Layer>,
        pieces: impl IntoIterator<Item = Piece>,
        connections: impl IntoIterator<Item = Connection>,
    ) -> Result<Self, Refusal> {
        if layers.is_empty() {
            return Err(Refusal::UnknownLayer);
        }
        let mut plan = Self {
            pieces: BTreeMap::new(),
            connections: BTreeMap::new(),
            layers,
        };
        let layers = plan.layer_ids();
        for piece in pieces {
            if !layers.contains(&piece.layer) {
                return Err(Refusal::UnknownLayer);
            }
            if !piece.is_within_reach() {
                return Err(Refusal::OutOfRange);
            }
            plan.pieces.insert(piece.id, Arc::new(piece));
        }
        for connection in connections {
            let [first, second] = connection.ends();
            if first == second {
                return Err(Refusal::UnknownEndpoint);
            }
            for end in [first, second] {
                let piece = plan.piece(end.piece).ok_or(Refusal::UnknownPiece)?;
                if piece.geometry.is_some() && piece.endpoint(end.index).is_none() {
                    return Err(Refusal::UnknownEndpoint);
                }
                if plan.is_connected(end) {
                    return Err(Refusal::Connected);
                }
            }
            plan.join(connection);
        }
        Ok(plan)
    }

    /// Every piece in the order of its ID.
    pub fn pieces(&self) -> impl ExactSizeIterator<Item = &Arc<Piece>> {
        self.pieces.values()
    }

    /// The piece with this ID.
    #[must_use]
    pub fn piece(&self, id: ObjectId) -> Option<&Arc<Piece>> {
        self.pieces.get(&id)
    }

    /// Every layer, the lowest first.
    #[must_use]
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// The layer with this ID.
    #[must_use]
    pub fn layer(&self, id: ObjectId) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    fn layer_ids(&self) -> BTreeSet<ObjectId> {
        self.layers.iter().map(|layer| layer.id).collect()
    }

    /// Every connection once.
    pub fn connections(&self) -> impl Iterator<Item = Connection> {
        self.connections
            .iter()
            .filter(|(from, to)| from < to)
            .map(|(from, to)| Connection::new(*from, *to))
    }

    /// The endpoint that is joined to `end`.
    #[must_use]
    pub fn connected(&self, end: EndpointRef) -> Option<EndpointRef> {
        self.connections.get(&end).copied()
    }

    /// The joined endpoints of a piece, each with its partner.
    pub fn connections_of(
        &self,
        piece: ObjectId,
    ) -> impl Iterator<Item = (EndpointRef, EndpointRef)> {
        let end = |index| EndpointRef {
            piece,
            index: EndpointIndex(index),
        };
        self.connections
            .range(end(0)..=end(usize::MAX))
            .map(|(from, to)| (*from, *to))
    }

    /// Whether another endpoint is joined to `end`.
    #[must_use]
    pub fn is_connected(&self, end: EndpointRef) -> bool {
        self.connections.contains_key(&end)
    }

    /// Where an endpoint lies on the layout.
    #[must_use]
    pub fn endpoint(&self, end: EndpointRef) -> Option<Pose> {
        self.piece(end.piece)?.endpoint(end.index)
    }

    /// The endpoints that nothing is joined to.
    pub fn open_endpoints(&self) -> impl Iterator<Item = (EndpointRef, Pose)> {
        self.pieces().flat_map(|piece| {
            piece.endpoints().filter_map(|(index, pose)| {
                let end = EndpointRef {
                    piece: piece.id,
                    index,
                };
                (!self.is_connected(end)).then_some((end, pose))
            })
        })
    }

    /// The greatest ID in use, after which new ones begin.
    #[must_use]
    pub fn last_id(&self) -> ObjectId {
        let layers = self.layers.iter().map(|layer| layer.id).max();
        let pieces = self.pieces.last_key_value().map(|(id, _)| *id);
        layers.max(pieces).unwrap_or(ObjectId::FIRST)
    }

    /// The plan in which every piece without a shape has the one that `shape` knows for it.
    #[must_use]
    pub fn with_shapes(&self, shape: impl Fn(Source) -> Option<Arc<TrackGeometry>>) -> Self {
        let mut plan = self.clone();
        for piece in plan.pieces.values_mut() {
            if piece.geometry.is_none()
                && let Some(geometry) = shape(piece.source)
            {
                Arc::make_mut(piece).geometry = Some(geometry);
            }
        }
        plan
    }

    /// Makes the changes of an edit of this plan.
    pub fn apply(&mut self, edit: &Edit) {
        for change in edit.changes() {
            match change {
                Change::Piece { id, after, .. } => {
                    if let Some(piece) = after {
                        self.pieces.insert(*id, Arc::clone(piece));
                    } else {
                        self.pieces.remove(id);
                    }
                }
                Change::Joined(connection) => self.join(*connection),
                Change::Parted(connection) => {
                    for end in connection.ends() {
                        self.connections.remove(&end);
                    }
                }
                Change::Layer {
                    place,
                    before,
                    after,
                } => {
                    let start = (*place).min(self.layers.len());
                    let end = (start + usize::from(before.is_some())).min(self.layers.len());
                    self.layers.splice(start..end, after.clone());
                }
            }
        }
    }

    /// The piece, if neither it nor its layer is locked.
    pub(crate) fn editable(&self, id: ObjectId) -> Result<&Arc<Piece>, Refusal> {
        let piece = self.piece(id).ok_or(Refusal::UnknownPiece)?;
        let is_layer_locked = self.layer(piece.layer).is_some_and(|layer| layer.is_locked);
        if piece.is_locked || is_layer_locked {
            return Err(Refusal::Locked);
        }
        Ok(piece)
    }

    fn join(&mut self, connection: Connection) {
        let [first, second] = connection.ends();
        self.connections.insert(first, second);
        self.connections.insert(second, first);
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::FARTHEST;
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::test_track::id;
    use crate::test_track::line_of;

    #[test]
    fn an_endpoint_joined_to_itself_contradicts_the_plan() {
        let plan = line_of(1);
        let end = EndpointRef {
            piece: id(1),
            index: EndpointIndex(1),
        };
        let pieces = plan.pieces().map(|piece| Piece::clone(piece));
        let joined = [Connection::new(end, end)];
        let read = TrackPlan::from_parts(plan.layers().to_vec(), pieces, joined);
        assert_eq!(read, Err(Refusal::UnknownEndpoint));
    }

    #[test]
    fn nothing_beyond_reach_belongs_to_a_plan() {
        let plan = line_of(1);
        let far = FARTHEST.millimetres();
        let placed_at = |x: f64| {
            let pieces = plan.pieces().map(|piece| Piece {
                placement: Placement::new(DVec2::new(0.0, x), Angle::ZERO),
                ..Piece::clone(piece)
            });
            TrackPlan::from_parts(plan.layers().to_vec(), pieces, [])
        };
        assert!(placed_at(far).is_ok());
        for x in [far + 1.0, 1e300, f64::NAN] {
            assert_eq!(placed_at(x), Err(Refusal::OutOfRange), "{x}");
        }
    }
}
