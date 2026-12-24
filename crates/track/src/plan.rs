// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The state of a track plan.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::ObjectId;

use crate::connection::Connection;
use crate::connection::Insulation;
use crate::edit::Change;
use crate::edit::Edit;
use crate::layer::Layer;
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
    connections: BTreeMap<EndpointRef, Partner>,
    layers: Vec<Layer>,
}

/// What an endpoint is joined to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Partner {
    end: EndpointRef,
    /// Seen from the endpoint that this is the partner of.
    insulation: Insulation,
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
        for piece in pieces {
            if plan.layer(piece.layer).is_none() {
                return Err(Refusal::UnknownLayer);
            }
            if !piece.placement.is_finite() {
                return Err(Refusal::OutOfRange);
            }
            plan.pieces.insert(piece.id, Arc::new(piece));
        }
        for connection in connections {
            for end in connection.ends() {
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

    /// Every connection once.
    pub fn connections(&self) -> impl Iterator<Item = Connection> {
        self.connections
            .iter()
            .filter(|(from, to)| **from < to.end)
            .map(|(from, to)| Connection::insulated(*from, to.end, to.insulation))
    }

    /// The connection at `end`.
    #[must_use]
    pub fn connection(&self, end: EndpointRef) -> Option<Connection> {
        let partner = self.connections.get(&end)?;
        Some(Connection::insulated(end, partner.end, partner.insulation))
    }

    /// The insulation of the joint at `end`, seen from there.
    #[must_use]
    pub fn insulation(&self, end: EndpointRef) -> Insulation {
        let partner = self.connections.get(&end);
        partner.map_or(Insulation::None, |partner| partner.insulation)
    }

    /// The endpoint that is joined to `end`.
    #[must_use]
    pub fn connected(&self, end: EndpointRef) -> Option<EndpointRef> {
        self.connections.get(&end).map(|partner| partner.end)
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
            .map(|(from, to)| (*from, to.end))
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

    /// Whether there is such a piece and neither it nor its layer is locked.
    #[must_use]
    pub fn is_editable(&self, id: ObjectId) -> bool {
        self.editable(id).is_ok()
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
        let insulation = connection.insulation();
        let partner = Partner {
            end: second,
            insulation,
        };
        self.connections.insert(first, partner);
        let partner = Partner {
            end: first,
            insulation: insulation.swapped(),
        };
        self.connections.insert(second, partner);
    }
}
