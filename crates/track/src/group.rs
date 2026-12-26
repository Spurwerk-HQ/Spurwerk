// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Drawings that are one object (R-TRK-12).

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_shared_kernel::api::ObjectId;

use crate::drawing_look::DrawingLook;
use crate::drawing_look::NewDrawing;
use crate::drawing_object::DrawingObject;
use crate::drawing_object::DrawingShape;
use crate::edit::Change;
use crate::edit::Edit;
use crate::object::Object;
use crate::piece::ImportedAs;
use crate::plan::TrackPlan;
use crate::purpose::Purpose;
use crate::refusal::Refusal;

/// Several figures that are one object, such as the outline of a building.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// The figures, at least one, the lowest first. None is a note, a marker, a group itself or a
    /// dimension line that follows track.
    pub figures: Vec<NewDrawing>,
    /// What the file of another program says about the object.
    pub imported_as: Option<Arc<ImportedAs>>,
}

impl Group {
    /// The most figures of a group.
    pub const MOST_FIGURES: usize = 10_000;

    /// The texts of the figures, one below the other.
    #[must_use]
    pub fn words(&self) -> String {
        let texts = self
            .figures
            .iter()
            .filter_map(|figure| match &figure.shape {
                DrawingShape::Text(label) => Some(label.text.as_str()),
                DrawingShape::Line(_)
                | DrawingShape::Dimension(_)
                | DrawingShape::Rectangle(_)
                | DrawingShape::Ellipse(_)
                | DrawingShape::Path(_)
                | DrawingShape::Note(_)
                | DrawingShape::Marker(_)
                | DrawingShape::Group(_) => None,
            });
        texts.collect::<Vec<_>>().join("\n")
    }

    pub(crate) fn is_valid(&self) -> bool {
        let is_figure = |figure: &NewDrawing| {
            let is_part = match &figure.shape {
                DrawingShape::Line(_)
                | DrawingShape::Rectangle(_)
                | DrawingShape::Ellipse(_)
                | DrawingShape::Path(_)
                | DrawingShape::Text(_) => true,
                DrawingShape::Dimension(dimension) => dimension.anchors == [None; 2],
                DrawingShape::Note(_) | DrawingShape::Marker(_) | DrawingShape::Group(_) => false,
            };
            is_part && figure.is_valid()
        };
        (1..=Self::MOST_FIGURES).contains(&self.figures.len()) && self.figures.iter().all(is_figure)
    }
}

/// A shape of a drawing object with how to draw it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure<'a> {
    /// What it shows and where.
    pub shape: &'a DrawingShape,
    /// How it looks.
    pub look: DrawingLook,
    /// What it stands for; a figure of a group stands for what the group does unless it says more.
    pub purpose: Purpose,
}

impl DrawingObject {
    /// What there is to draw, the lowest first: the figures of a group, or the object itself.
    pub fn figures(&self) -> impl Iterator<Item = Figure<'_>> {
        let (figures, single) = match &self.shape {
            DrawingShape::Group(group) => (group.figures.as_slice(), None),
            DrawingShape::Line(_)
            | DrawingShape::Dimension(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_)
            | DrawingShape::Text(_)
            | DrawingShape::Note(_)
            | DrawingShape::Marker(_) => {
                let itself = Figure {
                    shape: &self.shape,
                    look: self.look,
                    purpose: self.purpose,
                };
                (&[][..], Some(itself))
            }
        };
        let figures = figures.iter().map(|figure| Figure {
            shape: &figure.shape,
            look: figure.look,
            purpose: if figure.purpose == Purpose::Sketch {
                self.purpose
            } else {
                figure.purpose
            },
        });
        figures.chain(single)
    }
}

impl TrackPlan {
    /// Puts the figures of the groups among `objects` in the place of the groups, numbered from
    /// `first_id` on.
    ///
    /// # Errors
    ///
    /// The refusal says that an object is unknown or locked.
    pub fn ungroup(
        &self,
        objects: &BTreeSet<ObjectId>,
        first_id: ObjectId,
    ) -> Result<Edit, Refusal> {
        let mut edit = Edit::default();
        let mut next = Some(first_id);
        for id in objects {
            let Object::Drawing(before) = self.editable_object(*id)? else {
                continue;
            };
            let DrawingShape::Group(group) = &before.shape else {
                continue;
            };
            edit.push(Change::Drawing {
                id: *id,
                before: Some(Arc::clone(before)),
                after: None,
            });
            let first = next.ok_or(Refusal::Full)?;
            let figures = self.annotate(group.figures.iter().cloned(), before.layer, first)?;
            for _ in &group.figures {
                next = next.and_then(ObjectId::next);
            }
            edit.append(figures);
        }
        Ok(edit)
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use spwk_geometry::api::Placement;
    use spwk_geometry::api::Pose;
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::Length;

    use super::*;
    use crate::drawing_object::Frame;
    use crate::drawing_object::Label;
    use crate::layer::Colour;
    use crate::test_track::id;
    use crate::test_track::line_of;

    fn shed() -> Group {
        let walls = Frame::between(DVec2::ZERO, DVec2::new(80.0, 40.0));
        let red = DrawingLook {
            colour: Some(Colour([200, 0, 0])),
            is_filled: true,
            ..DrawingLook::default()
        };
        let sign = Label {
            start: Pose::new(DVec2::new(10.0, 50.0), Angle::ZERO),
            text_size: Length::from_millimetres(10.0),
            text: "Shed".to_owned(),
        };
        Group {
            figures: vec![
                NewDrawing {
                    look: red,
                    ..DrawingShape::Rectangle(walls).into()
                },
                DrawingShape::Text(sign).into(),
            ],
            imported_as: None,
        }
    }

    #[test]
    fn a_group_moves_as_one_object() {
        let shape = DrawingShape::Group(shed());
        assert!(shape.is_valid());
        assert_eq!(shed().words(), "Shed");
        assert_eq!(shape.bounds().greatest(), DVec2::new(80.0, 60.0));
        assert_eq!(shape.lines(Length::from_millimetres(0.1)).len(), 1);
        let away = DVec2::new(100.0, 0.0);
        let moved = shape.clone().placed(Placement::new(away, Angle::ZERO));
        assert_eq!(moved.bounds().greatest(), DVec2::new(180.0, 60.0));
        assert_eq!(moved.start().position, shape.start().position + away);
    }

    #[test]
    fn a_group_holds_figures_alone() {
        let nothing = Group {
            figures: Vec::new(),
            ..shed()
        };
        let nested = Group {
            figures: vec![DrawingShape::Group(shed()).into()],
            ..shed()
        };
        let mut many = shed();
        let figure = many.figures[0].clone();
        many.figures = vec![figure; Group::MOST_FIGURES + 1];
        for group in [nothing, nested, many] {
            assert!(!DrawingShape::Group(group).is_valid());
        }
    }

    #[test]
    fn the_figures_of_a_group_become_objects() {
        let mut plan = line_of(1);
        let layer = plan.layers()[0].id;
        let building = NewDrawing {
            purpose: Purpose::Building,
            ..DrawingShape::Group(shed()).into()
        };
        plan.apply(&plan.annotate([building], layer, id(9)).unwrap());
        assert_eq!(plan.drawing(id(9)).unwrap().figures().count(), 2);
        // Track has no figures and stays as it is.
        let both = BTreeSet::from([id(1), id(9)]);
        let edit = plan.ungroup(&both, id(10)).unwrap();
        let mut after = plan.clone();
        after.apply(&edit);
        assert!(after.piece(id(1)).is_some());
        let shapes = after.drawings().map(|one| (one.id, one.shape.clone()));
        let figures = shed().figures.into_iter().map(|figure| figure.shape);
        assert!(shapes.eq([id(10), id(11)].into_iter().zip(figures)));
        after.apply(&edit.reversed());
        assert_eq!(after, plan);
        plan.apply(&plan.set_locked(&[id(9)].into(), true).unwrap());
        assert_eq!(plan.ungroup(&both, id(10)), Err(Refusal::Locked));
    }
}
