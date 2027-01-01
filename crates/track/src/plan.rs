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

use crate::connection::Connection;
use crate::connection::Insulation;
use crate::drawing_object::DrawingObject;
use crate::drawing_object::DrawingShape;
use crate::edit::Change;
use crate::edit::Edit;
use crate::edit::give_shape;
use crate::grading::is_height;
use crate::layer::Layer;
use crate::object::Object;
use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::piece::Source;
use crate::refusal::Refusal;

/// The track pieces of a layout with their connections, and the drawing objects, all on layers.
///
/// A clone shares its pieces, so a snapshot for another thread is cheap.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackPlan {
    pieces: BTreeMap<ObjectId, Arc<Piece>>,
    drawings: BTreeMap<ObjectId, Arc<DrawingObject>>,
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
            drawings: BTreeMap::new(),
            connections: BTreeMap::new(),
            layers: vec![Layer::new(ObjectId::FIRST, String::new())],
        }
    }
}

impl TrackPlan {
    /// The most curves that the ways of all pieces have together.
    pub const MOST_CURVES: usize = 500_000;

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
            drawings: BTreeMap::new(),
            connections: BTreeMap::new(),
            layers,
        };
        let layers = plan.layer_ids();
        for piece in pieces {
            if !layers.contains(&piece.layer) {
                return Err(Refusal::UnknownLayer);
            }
            if !piece.is_within_reach() || !piece.heights.values().copied().all(is_height) {
                return Err(Refusal::OutOfRange);
            }
            let has_end = |end: &EndpointIndex| piece.endpoint(*end).is_some();
            if piece.geometry.is_some() && !piece.heights.keys().all(has_end) {
                return Err(Refusal::UnknownEndpoint);
            }
            plan.pieces.insert(piece.id, Arc::new(piece));
        }
        if plan.curve_count() > Self::MOST_CURVES {
            return Err(Refusal::Full);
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

    /// The plan with drawing objects, as a file holds them, in place of its own.
    ///
    /// # Errors
    ///
    /// The error says what contradicts the rest of the plan.
    pub fn with_drawings(
        mut self,
        drawings: impl IntoIterator<Item = DrawingObject>,
    ) -> Result<Self, Refusal> {
        self.drawings.clear();
        let layers = self.layer_ids();
        for drawing in drawings {
            if !layers.contains(&drawing.layer) {
                return Err(Refusal::UnknownLayer);
            }
            if !drawing.is_valid() {
                return Err(Refusal::OutOfRange);
            }
            if let DrawingShape::Dimension(dimension) = &drawing.shape {
                let mut anchors = dimension.anchors.iter().flatten();
                if !anchors.all(|anchor| self.pieces.contains_key(&anchor.piece)) {
                    return Err(Refusal::UnknownPiece);
                }
            }
            self.drawings.insert(drawing.id, Arc::new(drawing));
        }
        Ok(self)
    }

    /// Whether the plan still holds at most [`Self::MOST_CURVES`] curves after `edit`, or no more
    /// than before it.
    #[must_use]
    pub fn has_room_for(&self, edit: &Edit) -> bool {
        let count = |piece: &Option<Arc<Piece>>| piece.as_deref().map_or(0, Piece::curve_count);
        let changed = edit.changes().iter().filter_map(|change| match change {
            Change::Piece { before, after, .. } => Some((count(before), count(after))),
            Change::Drawing { .. }
            | Change::Joined(_)
            | Change::Parted(_)
            | Change::Layer { .. } => None,
        });
        let (gone, come) = changed.fold((0, 0), |(gone, come), (before, after)| {
            (gone + before, come + after)
        });
        come <= gone || self.curve_count() + come - gone <= Self::MOST_CURVES
    }

    fn curve_count(&self) -> usize {
        self.pieces().map(|piece| piece.curve_count()).sum()
    }

    /// Every piece in the order of its ID.
    pub fn pieces(&self) -> impl ExactSizeIterator<Item = &Arc<Piece>> + DoubleEndedIterator {
        self.pieces.values()
    }

    /// The piece with this ID.
    #[must_use]
    pub fn piece(&self, id: ObjectId) -> Option<&Arc<Piece>> {
        self.pieces.get(&id)
    }

    /// Every drawing object in the order of its ID.
    pub fn drawings(&self) -> impl ExactSizeIterator<Item = &Arc<DrawingObject>> {
        self.drawings.values()
    }

    /// The drawing object with this ID.
    #[must_use]
    pub fn drawing(&self, id: ObjectId) -> Option<&Arc<DrawingObject>> {
        self.drawings.get(&id)
    }

    /// Every piece and then every drawing object.
    pub fn objects(&self) -> impl Iterator<Item = Object<'_>> {
        let drawings = self.drawings().map(Object::Drawing);
        self.pieces().map(Object::Piece).chain(drawings)
    }

    /// The piece or drawing object with this ID.
    #[must_use]
    pub fn object(&self, id: ObjectId) -> Option<Object<'_>> {
        let piece = self.piece(id).map(Object::Piece);
        piece.or_else(|| self.drawing(id).map(Object::Drawing))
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

    /// The IDs of all layers, for finding those of many objects.
    fn layer_ids(&self) -> BTreeSet<ObjectId> {
        self.layers.iter().map(|layer| layer.id).collect()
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
        let drawings = self.drawings.last_key_value().map(|(id, _)| *id);
        layers.max(pieces).max(drawings).unwrap_or(ObjectId::FIRST)
    }

    /// The plan in which every piece without a shape has the one that `shape` knows for it.
    #[must_use]
    pub fn with_shapes(&self, shape: &impl Fn(Source) -> Option<Arc<TrackGeometry>>) -> Self {
        let mut plan = self.clone();
        for piece in plan.pieces.values_mut() {
            give_shape(piece, shape);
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
                Change::Drawing { id, after, .. } => {
                    if let Some(drawing) = after {
                        self.drawings.insert(*id, Arc::clone(drawing));
                    } else {
                        self.drawings.remove(id);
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

    /// Whether there is such an object and neither it nor its layer is locked.
    #[must_use]
    pub fn is_editable(&self, id: ObjectId) -> bool {
        self.editable_object(id).is_ok()
    }

    /// The object, if neither it nor its layer is locked.
    pub(crate) fn editable_object(&self, id: ObjectId) -> Result<Object<'_>, Refusal> {
        let object = self.object(id).ok_or(Refusal::UnknownPiece)?;
        let layer = self.layer(object.layer());
        if object.is_locked() || layer.is_some_and(|layer| layer.is_locked) {
            return Err(Refusal::Locked);
        }
        Ok(object)
    }

    /// The piece, if neither it nor its layer is locked.
    pub(crate) fn editable(&self, id: ObjectId) -> Result<&Arc<Piece>, Refusal> {
        match self.editable_object(id)? {
            Object::Piece(piece) => Ok(piece),
            Object::Drawing(_) => Err(Refusal::UnknownPiece),
        }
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

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::Curve;
    use spwk_geometry::api::FARTHEST;
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::dimension::Anchor;
    use crate::dimension::AnchorPlace;
    use crate::dimension::Dimension;
    use crate::drawing_look::NewDrawing;
    use crate::drawing_object::Frame;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::mm;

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
    fn a_plan_has_room_for_so_many_curves() {
        let straight = |index: u32| {
            let [from, to] = [index, index + 1].map(|x| DVec2::new(x.into(), 0.0));
            Curve::between(from, to).unwrap()
        };
        let way = (0..).map(straight).take(TrackGeometry::MOST_CURVES);
        let way: Vec<_> = way.collect();
        let shape = TrackGeometry::new(Vec::new(), [(String::new(), vec![way])]);
        let shape = Arc::new(shape.unwrap());
        let plan = line_of(1);
        let piece = |number: usize| Piece {
            id: id(number as u64),
            geometry: Some(Arc::clone(&shape)),
            ..Piece::clone(plan.pieces().next().unwrap())
        };
        let holding =
            |count| TrackPlan::from_parts(plan.layers().to_vec(), (1..=count).map(piece), []);
        let most = TrackPlan::MOST_CURVES / TrackGeometry::MOST_CURVES;
        let full = holding(most).unwrap();
        assert_eq!(holding(most + 1), Err(Refusal::Full));

        let change = |number, before, after| {
            let mut edit = Edit::default();
            edit.push(Change::Piece {
                id: id(number as u64),
                before,
                after,
            });
            edit
        };
        let one = Arc::new(piece(most));
        let more = change(most + 1, None, Some(Arc::new(piece(most + 1))));
        assert!(!full.has_room_for(&more));
        let same = change(most, Some(Arc::clone(&one)), Some(Arc::clone(&one)));
        assert!(full.has_room_for(&same));
        let mut swap = change(most, Some(one), None);
        swap.append(more);
        assert!(full.has_room_for(&swap));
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
        let frame = |x: f64, size: f64| Frame {
            centre: Pose::new(DVec2::new(x, 0.0), Angle::ZERO),
            width: mm(size),
            height: mm(1.0),
        };
        let place = AnchorPlace::Within(DVec2::new(1e300, 0.0));
        let anchor = Anchor {
            piece: id(1),
            place,
        };
        let dimension = |anchor| {
            DrawingShape::Dimension(Dimension {
                ends: [DVec2::ZERO, DVec2::X],
                anchors: [anchor, None],
                offset: mm(1.0),
                text_size: mm(1.0),
            })
        };
        let drawn = |shape| {
            let drawing = DrawingObject::new(id(9), plan.layers()[0].id, NewDrawing::from(shape));
            plan.clone().with_drawings([drawing])
        };
        assert!(drawn(DrawingShape::Ellipse(frame(far, far))).is_ok());
        assert!(drawn(dimension(None)).is_ok());
        for shape in [
            DrawingShape::Rectangle(frame(-far - 1.0, 1.0)),
            DrawingShape::Ellipse(frame(0.0, far + 1.0)),
            DrawingShape::Line([DVec2::ZERO, DVec2::new(0.0, 1e160)]),
            dimension(Some(anchor)),
        ] {
            assert_eq!(drawn(shape), Err(Refusal::OutOfRange));
        }
    }
}
