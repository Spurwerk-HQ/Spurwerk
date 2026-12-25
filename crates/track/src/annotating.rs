// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Adding drawing objects and changing what they show (R-TRK-12).

use std::sync::Arc;

use spwk_shared_kernel::api::ObjectId;

use crate::drawing_look::NewDrawing;
use crate::drawing_object::DrawingObject;
use crate::drawing_object::DrawingShape;
use crate::edit::Change;
use crate::edit::Edit;
use crate::object::Object;
use crate::plan::TrackPlan;
use crate::purpose::Purpose;
use crate::refusal::Refusal;

impl TrackPlan {
    /// Adds drawing objects to a layer, numbered from `first_id` on.
    ///
    /// # Errors
    ///
    /// The refusal says that the layer is unknown or locked, or that a shape shows nothing.
    pub fn annotate<Drawing: Into<NewDrawing>>(
        &self,
        drawings: impl IntoIterator<Item = Drawing>,
        layer: ObjectId,
        first_id: ObjectId,
    ) -> Result<Edit, Refusal> {
        if self.layer(layer).ok_or(Refusal::UnknownLayer)?.is_locked {
            return Err(Refusal::Locked);
        }
        let mut next = Some(first_id);
        let mut edit = Edit::default();
        for drawing in drawings {
            let drawing = drawing.into();
            if !drawing.is_valid() {
                return Err(Refusal::OutOfRange);
            }
            let id = next.ok_or(Refusal::Full)?;
            next = id.next();
            let drawing = DrawingObject::new(id, layer, drawing);
            edit.push(Change::Drawing {
                id,
                before: None,
                after: Some(Arc::new(drawing)),
            });
        }
        Ok(edit)
    }

    /// Lets a drawing object show something else.
    ///
    /// # Errors
    ///
    /// The refusal says that the object is unknown or locked, or that the shape shows nothing.
    pub fn redraw(&self, id: ObjectId, shape: DrawingShape) -> Result<Edit, Refusal> {
        let Object::Drawing(before) = self.editable_object(id)? else {
            return Err(Refusal::UnknownPiece);
        };
        if !shape.is_valid() {
            return Err(Refusal::OutOfRange);
        }
        let mut edit = Edit::default();
        if before.shape != shape {
            edit.push(redrawn(before, before.redrawn(shape)));
        }
        Ok(edit)
    }

    /// Lets a drawing object stand for something else.
    ///
    /// # Errors
    ///
    /// The refusal says that the object is unknown or locked, or that its shape cannot stand for
    /// `purpose`.
    pub fn set_purpose(&self, id: ObjectId, purpose: Purpose) -> Result<Edit, Refusal> {
        let Object::Drawing(before) = self.editable_object(id)? else {
            return Err(Refusal::UnknownPiece);
        };
        if !purpose.is_valid() || !purpose.fits(&before.shape) {
            return Err(Refusal::OutOfRange);
        }
        let mut edit = Edit::default();
        if before.purpose != purpose {
            let after = DrawingObject {
                purpose,
                ..DrawingObject::clone(before)
            };
            edit.push(redrawn(before, after));
        }
        Ok(edit)
    }
}

pub(crate) fn redrawn(before: &Arc<DrawingObject>, after: DrawingObject) -> Change {
    Change::Drawing {
        id: before.id,
        before: Some(Arc::clone(before)),
        after: Some(Arc::new(after)),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;

    use glam::DVec2;
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::Length;

    use super::*;
    use crate::connecting::Tolerance;
    use crate::drawing_look::DrawingLook;
    use crate::drawing_look::LineType;
    use crate::drawing_look::LineWidth;
    use crate::drawing_object::Frame;
    use crate::layer::Colour;
    use crate::test_track::id;
    use crate::test_track::line_of;

    fn line(from: (f64, f64), to: (f64, f64)) -> DrawingShape {
        DrawingShape::Line([from.into(), to.into()])
    }

    /// Four pieces of track and the line with the ID 9.
    fn annotated() -> TrackPlan {
        let mut plan = line_of(4);
        let layer = plan.layers()[0].id;
        let edit = plan.annotate([line((0.0, 0.0), (10.0, 0.0))], layer, id(9));
        plan.apply(&edit.unwrap());
        plan
    }

    fn after(plan: &TrackPlan, edit: Result<Edit, Refusal>) -> TrackPlan {
        let mut after = plan.clone();
        let edit = edit.unwrap();
        after.apply(&edit);
        let mut before = after.clone();
        before.apply(&edit.reversed());
        assert_eq!(before, *plan);
        after
    }

    #[test]
    fn a_drawing_object_follows_the_commands_for_track() {
        let plan = annotated();
        assert_eq!(plan.last_id(), id(9));
        let both = BTreeSet::from([id(4), id(9)]);
        let tolerance = Tolerance::default();
        let up = Placement::new(DVec2::new(0.0, 50.0), Angle::ZERO);

        let moved = after(&plan, plan.move_pieces(&both, up, tolerance));
        let shape = &moved.drawing(id(9)).unwrap().shape;
        assert_eq!(*shape, line((0.0, 50.0), (10.0, 50.0)));

        let mirror = up.mirrored();
        let edit = plan.mirror_pieces(&both, mirror, &BTreeMap::new(), tolerance);
        let mirrored = after(&plan, edit);
        let shape = &mirrored.drawing(id(9)).unwrap().shape;
        assert_eq!(*shape, line((0.0, 50.0), (10.0, 50.0)));

        let gone = after(&plan, plan.remove(&both));
        assert_eq!(gone.objects().count(), 3);
        assert_eq!(plan.groups(&both), [[id(4)].into(), [id(9)].into()]);
    }

    #[test]
    fn a_locked_drawing_object_stays_as_it_is() {
        let plan = annotated();
        let only = BTreeSet::from([id(9)]);
        let locked = after(&plan, plan.set_locked(&only, true));
        assert!(!locked.is_editable(id(9)));
        assert_eq!(locked.remove(&only), Err(Refusal::Locked));
        let other = line((0.0, 0.0), (20.0, 0.0));
        assert_eq!(locked.redraw(id(9), other.clone()), Err(Refusal::Locked));
        let longer = after(&plan, plan.redraw(id(9), other.clone()));
        assert_eq!(longer.drawing(id(9)).unwrap().shape, other);
    }

    #[test]
    fn a_layer_with_a_drawing_object_is_in_use() {
        let plan = annotated();
        let layer = crate::layer::Layer::new(id(20), "Notes".to_owned());
        let plan = after(&plan, Ok(plan.put_layer(layer)));
        let plan = after(&plan, plan.move_to_layer(&[id(9)].into(), id(20)));
        assert_eq!(plan.remove_layer(id(20)), Err(Refusal::LayerInUse));
    }

    #[test]
    fn copies_of_drawing_objects_are_placed_with_the_track() {
        let plan = annotated();
        let layer = plan.layers()[0].id;
        let clipping = plan.clipping(&[id(1), id(9)].into()).unwrap();
        assert_eq!(clipping.count(), 2);
        let up = Placement::new(DVec2::new(0.0, 50.0), Angle::ZERO);
        let edit = plan.paste(&clipping, up, layer, id(10), Tolerance::default());
        let plan = after(&plan, edit);
        assert!(plan.piece(id(10)).is_some());
        let shape = &plan.drawing(id(11)).unwrap().shape;
        assert_eq!(*shape, line((0.0, 50.0), (10.0, 50.0)));
        let only = plan.clipping(&[id(9)].into()).unwrap();
        assert_eq!(only.bounds().unwrap().greatest(), DVec2::new(10.0, 0.0));
    }

    #[test]
    fn a_look_and_a_purpose_stay_with_their_object() {
        let mut plan = line_of(1);
        let layer = plan.layers()[0].id;
        let look = DrawingLook {
            colour: Some(Colour([200, 0, 0])),
            width: LineWidth::Heavy,
            line: LineType::Centre,
            is_filled: true,
        };
        let shape = line((0.0, 0.0), (10.0, 0.0));
        let drawing = NewDrawing {
            look,
            purpose: Purpose::TableEdge,
            ..shape.into()
        };
        plan.apply(&plan.annotate([drawing.clone()], layer, id(9)).unwrap());
        let longer = line((0.0, 0.0), (20.0, 0.0));
        plan.apply(&plan.redraw(id(9), longer).unwrap());
        let clipping = plan.clipping(&[id(9)].into()).unwrap();
        let away = Placement::new(DVec2::new(0.0, 50.0), Angle::ZERO);
        let edit = plan.paste(&clipping, away, layer, id(10), Tolerance::default());
        plan.apply(&edit.unwrap());
        for drawing in [9, 10] {
            let drawing = plan.drawing(id(drawing)).unwrap();
            assert_eq!(drawing.look, look);
            assert_eq!(drawing.purpose, Purpose::TableEdge);
        }
        let look = DrawingLook {
            width: LineWidth::Real(Length::ZERO),
            ..look
        };
        let edit = plan.annotate([NewDrawing { look, ..drawing }], layer, id(11));
        assert_eq!(edit, Err(Refusal::OutOfRange));
    }

    #[test]
    fn an_object_stands_for_what_its_shape_can() {
        let plan = annotated();
        let benchwork = Purpose::Benchwork(None);
        let timber = after(&plan, plan.set_purpose(id(9), benchwork));
        assert_eq!(timber.drawing(id(9)).unwrap().purpose, benchwork);
        let area = DrawingShape::Rectangle(Frame::between(DVec2::ZERO, DVec2::ONE));
        let area = after(&timber, timber.redraw(id(9), area));
        assert_eq!(area.drawing(id(9)).unwrap().purpose, Purpose::Sketch);
        assert_eq!(area.set_purpose(id(9), benchwork), Err(Refusal::OutOfRange));
        assert_eq!(
            plan.set_purpose(id(1), benchwork),
            Err(Refusal::UnknownPiece)
        );
    }

    #[test]
    fn a_shape_that_shows_nothing_is_refused() {
        let plan = annotated();
        let layer = plan.layers()[0].id;
        let nothing = line((1.0, 1.0), (1.0, 1.0));
        let edit = plan.annotate([nothing.clone()], layer, id(10));
        assert_eq!(edit, Err(Refusal::OutOfRange));
        assert_eq!(plan.redraw(id(9), nothing), Err(Refusal::OutOfRange));
    }
}
