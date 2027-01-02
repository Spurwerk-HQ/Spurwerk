// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Moving and turning pieces, and changing what holds them.

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::ObjectId;

use crate::annotating::redrawn;
use crate::connecting::Parting;
use crate::connecting::Partners;
use crate::connecting::Tolerance;
use crate::drawing_object::DrawingObject;
use crate::edit::Change;
use crate::edit::Edit;
use crate::layer::Layer;
use crate::object::Object;
use crate::piece::Piece;
use crate::plan::TrackPlan;
use crate::refusal::Refusal;

impl TrackPlan {
    /// Moves objects together by `movement`, a placement of the whole plan.
    ///
    /// Pieces stay joined to each other, part from the rest and join what they meet then.
    ///
    /// # Errors
    ///
    /// The refusal says that an object is unknown or locked, or that the movement mirrors or is not
    /// finite.
    pub fn move_pieces(
        &self,
        pieces: &BTreeSet<ObjectId>,
        movement: Placement,
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        if !movement.is_finite() || movement.is_mirrored() {
            return Err(Refusal::OutOfRange);
        }
        let mut edit = Edit::default();
        self.part(&mut edit, pieces, Parting::ToOthers);
        for id in pieces {
            edit.push(match self.editable_object(*id)? {
                Object::Piece(before) => {
                    let placement = before.placement.then(movement);
                    let after = Piece::clone(before);
                    changed(before, Piece { placement, ..after })
                }
                Object::Drawing(before) => redrawn(before, before.placed(movement)),
            });
        }
        self.join_after(&mut edit, pieces, Partners::OutsideGroup, tolerance);
        Ok(edit)
    }

    /// Moves groups of objects, each by a movement of its own, as [`move_pieces`](Self::move_pieces)
    /// does with one.
    ///
    /// # Errors
    ///
    /// The refusal says what keeps one of the groups from moving.
    pub fn move_groups(
        &self,
        groups: &[(BTreeSet<ObjectId>, Placement)],
        tolerance: Tolerance,
    ) -> Result<Edit, Refusal> {
        let mut plan = self.clone();
        let mut edit = Edit::default();
        for (pieces, movement) in groups {
            let step = plan.move_pieces(pieces, *movement, tolerance)?;
            plan.apply(&step);
            edit.append(step);
        }
        Ok(edit)
    }

    /// Locks objects against changes or releases them.
    ///
    /// # Errors
    ///
    /// The refusal says that an object is unknown.
    pub fn set_locked(
        &self,
        pieces: &BTreeSet<ObjectId>,
        is_locked: bool,
    ) -> Result<Edit, Refusal> {
        let mut edit = Edit::default();
        for id in pieces {
            let object = self.object(*id).ok_or(Refusal::UnknownPiece)?;
            if object.is_locked() != is_locked {
                edit.push(match object {
                    Object::Piece(before) => {
                        let after = Piece::clone(before);
                        changed(before, Piece { is_locked, ..after })
                    }
                    Object::Drawing(before) => {
                        let after = DrawingObject::clone(before);
                        redrawn(before, DrawingObject { is_locked, ..after })
                    }
                });
            }
        }
        Ok(edit)
    }

    /// Moves objects to another layer.
    ///
    /// # Errors
    ///
    /// The refusal says that an object or layer is unknown or locked.
    pub fn move_to_layer(
        &self,
        pieces: &BTreeSet<ObjectId>,
        layer: ObjectId,
    ) -> Result<Edit, Refusal> {
        if self.layer(layer).ok_or(Refusal::UnknownLayer)?.is_locked {
            return Err(Refusal::Locked);
        }
        let mut edit = Edit::default();
        for id in pieces {
            let object = self.editable_object(*id)?;
            if object.layer() != layer {
                edit.push(match object {
                    Object::Piece(before) => {
                        let after = Piece::clone(before);
                        changed(before, Piece { layer, ..after })
                    }
                    Object::Drawing(before) => {
                        let after = DrawingObject::clone(before);
                        redrawn(before, DrawingObject { layer, ..after })
                    }
                });
            }
        }
        Ok(edit)
    }

    /// Adds `layer` on top, or replaces the one with its ID.
    #[must_use]
    pub fn put_layer(&self, layer: Layer) -> Edit {
        let mut edit = Edit::default();
        let known = self.layers().iter().position(|known| known.id == layer.id);
        let before = self.layer(layer.id).cloned();
        if before.as_ref() != Some(&layer) {
            edit.push(Change::Layer {
                place: known.unwrap_or(self.layers().len()),
                before,
                after: Some(layer),
            });
        }
        edit
    }

    /// Takes away an empty layer.
    ///
    /// # Errors
    ///
    /// The refusal says that the layer is unknown, holds objects or is the last one.
    pub fn remove_layer(&self, id: ObjectId) -> Result<Edit, Refusal> {
        let (place, layer) = self
            .layers()
            .iter()
            .enumerate()
            .find(|(_, layer)| layer.id == id)
            .ok_or(Refusal::UnknownLayer)?;
        let is_in_use = self.objects().any(|object| object.layer() == id);
        if is_in_use || self.layers().len() == 1 {
            return Err(Refusal::LayerInUse);
        }
        let mut edit = Edit::default();
        edit.push(Change::Layer {
            place,
            before: Some(layer.clone()),
            after: None,
        });
        Ok(edit)
    }
}

pub(crate) fn changed(before: &Arc<Piece>, after: Piece) -> Change {
    Change::Piece {
        id: before.id,
        before: Some(Arc::clone(before)),
        after: Some(Arc::new(after)),
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::test_track::id;
    use crate::test_track::line_of;

    #[test]
    fn a_moved_group_keeps_its_own_connections_and_finds_new_ones() {
        let plan = line_of(4);
        let group = BTreeSet::from([id(3), id(4)]);
        let away = Placement::new(DVec2::new(0.0, 50.0), Angle::ZERO);
        let mut moved = plan.clone();
        let edit = plan
            .move_pieces(&group, away, Tolerance::default())
            .unwrap();
        moved.apply(&edit);
        assert_eq!(moved.connections().count(), 2);

        let back = Placement::new(DVec2::new(0.0, -50.2), Angle::ZERO);
        let edit = moved
            .move_pieces(&group, back, Tolerance::default())
            .unwrap();
        moved.apply(&edit);
        assert_eq!(moved.connections().count(), 3);
    }

    #[test]
    fn a_locked_piece_or_layer_stays() {
        let mut plan = line_of(2);
        let both = BTreeSet::from([id(1), id(2)]);
        let edit = plan.set_locked(&BTreeSet::from([id(2)]), true).unwrap();
        plan.apply(&edit);
        let refused = plan.move_pieces(&both, Placement::IDENTITY, Tolerance::default());
        assert_eq!(refused, Err(Refusal::Locked));

        let mut layer = plan.layers()[0].clone();
        layer.is_locked = true;
        plan.apply(&plan.put_layer(layer));
        assert_eq!(plan.remove(&BTreeSet::from([id(1)])), Err(Refusal::Locked));
    }

    #[test]
    fn only_an_empty_layer_goes_and_never_the_last() {
        let mut plan = line_of(1);
        let first = plan.layers()[0].id;
        assert_eq!(plan.remove_layer(first), Err(Refusal::LayerInUse));
        let upper = Layer::new(id(9), "Upper level".to_owned());
        plan.apply(&plan.put_layer(upper.clone()));
        let edit = plan
            .move_to_layer(&BTreeSet::from([id(1)]), upper.id)
            .unwrap();
        plan.apply(&edit);
        plan.apply(&plan.remove_layer(first).unwrap());
        assert_eq!(plan.layers(), std::slice::from_ref(&upper));
        assert_eq!(plan.remove_layer(upper.id), Err(Refusal::LayerInUse));
    }
}
