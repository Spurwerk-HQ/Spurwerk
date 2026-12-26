// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The exact values of the selected objects (design system 12 §4).

use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Shape;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingShape;
use spwk_track::api::Heights;
use spwk_track::api::ImportedAs;
use spwk_track::api::Journey;
use spwk_track::api::Object;
use spwk_track::api::Piece;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::object_name;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Section;

use crate::drawing_form::DrawingForm;
use crate::layout_views::ViewContext;
use crate::measure_fields::FARTHEST;
use crate::measure_fields::LONGEST_TRACK;
use crate::measure_fields::SHORTEST_TRACK;
use crate::measure_fields::SMALLEST_TURN;
use crate::measure_text::MeasureForm;
use crate::project_desk::ProjectAccess;

mod arrangement;
mod bed;
mod fields;
mod heights;
mod imported;
mod joints;
mod purpose;

/// The panel with the fields of the selected drawing object.
#[derive(Debug, Default)]
pub(crate) struct Inspector {
    /// The object and what its fields hold, which can be wrong.
    drawing: Option<(Arc<DrawingObject>, DrawingForm)>,
}

impl Inspector {
    /// Fills `ui` with the values of the selection and returns the edit that the user asks for.
    ///
    /// `way` is the way between two selected pieces, and `heights` are those of the plan.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        selection: &Selection,
        way: Option<&Journey>,
        heights: &Heights,
    ) -> Option<Edit> {
        let track = context.state.project.track();
        let objects = selection.objects().iter();
        let objects: Vec<_> = objects.filter_map(|id| track.object(*id)).collect();
        let shown = Inspected::new(context, &objects, way, heights);
        let scroll = ScrollArea::vertical();
        scroll
            .show(ui, |ui| match objects.as_slice() {
                [] => {
                    let text = context.translator.text(MessageId::new("inspector-empty"));
                    Paragraph::new("empty", &text).show(ui, context.kit);
                    None
                }
                [object] => {
                    // Fields of another object are other fields.
                    ui.scope_builder(UiBuilder::new().id_salt(object.id()), |ui| match object {
                        Object::Piece(piece) => shown.piece(ui, piece),
                        Object::Drawing(drawing) => self.drawing(ui, &shown, drawing),
                    })
                    .inner
                }
                _ => shown.several(ui),
            })
            .inner
    }

    fn drawing(
        &mut self,
        ui: &mut Ui,
        shown: &Inspected<'_>,
        drawing: &Arc<DrawingObject>,
    ) -> Option<Edit> {
        let held = self.drawing.take();
        let held = held.filter(|(of, _)| Arc::ptr_eq(of, drawing));
        let (_, mut form) = held.unwrap_or_else(|| {
            let form = DrawingForm::new(drawing.shape.clone());
            (Arc::clone(drawing), form)
        });
        let before = form.clone();
        shown.section(ui, OBJECT, |ui| form.show(ui, shown.form));
        let origin = match &drawing.shape {
            DrawingShape::Marker(marker) => Some(&marker.imported_as),
            DrawingShape::Group(group) => group.imported_as.as_ref(),
            DrawingShape::Line(_)
            | DrawingShape::Dimension(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_)
            | DrawingShape::Text(_)
            | DrawingShape::Note(_) => None,
        };
        if let Some(own) = origin {
            shown.origin(ui, own);
        }
        let purpose = shown.purpose(ui, drawing);
        let shape = if form == before { None } else { form.shape() };
        self.drawing = Some((Arc::clone(drawing), form));
        let edit = shape.map(|shape| Edit::Redraw {
            object: drawing.id,
            shape,
        });
        let arrangement = shown.arrangement(ui);
        edit.or(purpose).or(arrangement)
    }
}

/// The key of the first section, which is headed by what is selected.
const OBJECT: MessageId = MessageId::new("inspector-track");
const ARRANGEMENT: MessageId = MessageId::new("inspector-arrangement");

/// The objects that the inspector shows.
struct Inspected<'a> {
    context: ViewContext<'a>,
    objects: &'a [Object<'a>],
    way: Option<&'a Journey>,
    heights: &'a Heights,
    form: MeasureForm<'a>,
}

impl<'a> Inspected<'a> {
    fn new(
        context: ViewContext<'a>,
        objects: &'a [Object<'a>],
        way: Option<&'a Journey>,
        heights: &'a Heights,
    ) -> Self {
        let track = context.state.project.track();
        let can_edit = context.state.access == ProjectAccess::Editable
            && objects.iter().all(|object| track.is_editable(object.id()));
        let form = MeasureForm {
            kit: context.kit,
            translator: context.translator,
            unit: context.lengths,
            access: if can_edit {
                FieldAccess::Editable
            } else {
                FieldAccess::ReadOnly
            },
            no_value: MessageId::new("value-mixed"),
        };
        Self {
            context,
            objects,
            way,
            heights,
            form,
        }
    }

    fn piece(&self, ui: &mut Ui, piece: &Piece) -> Option<Edit> {
        let track = self.section(ui, OBJECT, |ui| self.shape(ui, piece));
        if let Some(own) = &piece.imported_as {
            self.origin(ui, own);
        }
        let position = self.section(ui, MessageId::new("inspector-position"), |ui| {
            self.position(ui, piece)
        });
        let joints = self.joints(ui, piece);
        let heights = self.heights(ui, piece);
        let bed = self.bed(ui);
        let arrangement = self.arrangement(ui);
        let of_piece = track.or(position).or(joints).or(heights);
        of_piece.or(bed).or(arrangement)
    }

    /// What the file of another program says about the object.
    fn origin(&self, ui: &mut Ui, own: &ImportedAs) {
        let title = MessageId::new("inspector-imported");
        self.section(ui, title, |ui| imported::show(ui, self.context, own));
    }

    fn several(&self, ui: &mut Ui) -> Option<Edit> {
        self.section(ui, OBJECT, |ui| {
            let lengths = self.objects.iter().filter_map(|object| match object {
                Object::Piece(piece) => Some(piece.length()),
                Object::Drawing(_) => None,
            });
            let lengths: Vec<_> = lengths.collect();
            if !lengths.is_empty() {
                let length = lengths.into_iter().sum();
                self.fixed(ui, MessageId::new("inspector-total-length"), length);
            }
            if let Some(way) = self.way {
                self.fixed(ui, MessageId::new("inspector-way-between"), way.length);
            }
        });
        let bed = self.bed(ui);
        let arrangement = self.section(ui, ARRANGEMENT, |ui| {
            let turn = self.turn(ui);
            let layer = self.layer(ui);
            let lock = self.lock(ui);
            turn.or(layer).or(lock)
        });
        bed.or(arrangement)
    }

    fn arrangement(&self, ui: &mut Ui) -> Option<Edit> {
        self.section(ui, ARRANGEMENT, |ui| {
            let layer = self.layer(ui);
            let lock = self.lock(ui);
            layer.or(lock)
        })
    }

    /// Lets the user turn all objects about their middle by an angle.
    fn turn(&self, ui: &mut Ui) -> Option<Edit> {
        let bounds = self.objects.iter().map(|object| object.bounds());
        let bounds: Option<Vec<_>> = bounds.collect();
        let middle = bounds?.into_iter().reduce(Bounds::union)?.centre();
        let label = MessageId::new("inspector-turn-by");
        let range = -Angle::FULL_TURN..=Angle::FULL_TURN;
        let angle = self.form.show(ui, label, Some(Angle::ZERO), range)?;
        Some(Edit::Move {
            pieces: self.objects.iter().map(|object| object.id()).collect(),
            movement: Placement::turning(middle, angle),
        })
    }

    /// Adds a section; the first one is headed by what is selected.
    fn section<T>(&self, ui: &mut Ui, title: MessageId, content: impl FnOnce(&mut Ui) -> T) -> T {
        let translator = self.context.translator;
        let title_text = if title == OBJECT {
            self.name()
        } else {
            translator.text(title).into_owned()
        };
        Section::new(title.as_str(), &title_text).show(ui, self.context.kit, content)
    }

    fn name(&self) -> String {
        let translator = self.context.translator;
        match self.objects {
            [object] => object_name(&self.context.state.project, *object, translator),
            objects => {
                let count = Arguments::new().number("count", Number::whole(objects.len()));
                translator.text_with(MessageId::new("inspector-several"), &count)
            }
        }
    }

    /// The measures of the track; those of track without a fixed shape can be changed.
    fn shape(&self, ui: &mut Ui, piece: &Piece) -> Option<Edit> {
        let curves = piece.curves();
        let curve = match curves.as_slice() {
            [curve] if piece.has_free_shape() => Some(curve),
            _ => None,
        };
        let reshaped = match curve.map(|curve| (curve.start(), curve.shape())) {
            Some((start, Shape::Straight)) => {
                let label = MessageId::new("inspector-length");
                let range = SHORTEST_TRACK..=LONGEST_TRACK;
                let length = self.form.show(ui, label, Some(piece.length()), range);
                length.map(|length| Curve::straight(start, length))
            }
            Some((
                start,
                Shape::Arc {
                    radius,
                    side,
                    angle,
                },
            )) => {
                let label = MessageId::new("inspector-radius");
                let range = SHORTEST_TRACK..=LONGEST_TRACK;
                let new_radius = self.form.show(ui, label, Some(radius), range);
                let label = MessageId::new("inspector-angle");
                let new_angle =
                    self.form
                        .show(ui, label, Some(angle), SMALLEST_TURN..=Angle::FULL_TURN);
                self.fixed(ui, MessageId::new("inspector-length"), piece.length());
                (new_radius.is_some() || new_angle.is_some()).then(|| {
                    let radius = new_radius.unwrap_or(radius);
                    Curve::arc(start, radius, side, new_angle.unwrap_or(angle))
                })
            }
            Some((_, Shape::Clothoid { .. } | Shape::Bezier(_))) | None => {
                let tightest = curves.iter().filter_map(|curve| curve.tightest().radius());
                if let Some(radius) = tightest.min_by(Length::total_cmp) {
                    self.fixed(ui, MessageId::new("inspector-smallest-radius"), radius);
                }
                self.fixed(ui, MessageId::new("inspector-length"), piece.length());
                None
            }
        };
        let curve = reshaped?.ok()?;
        Some(Edit::Reshape {
            piece: piece.id,
            curves: vec![curve],
        })
    }

    /// Where the track begins and where it leads from there.
    fn position(&self, ui: &mut Ui, piece: &Piece) -> Option<Edit> {
        let start = piece.start();
        let far = -FARTHEST..=FARTHEST;
        let at = |value| Some(Length::from_millimetres(value));
        let label = MessageId::new("inspector-x");
        let x = self.form.show(ui, label, at(start.position.x), far.clone());
        let label = MessageId::new("inspector-y");
        let y = self.form.show(ui, label, at(start.position.y), far);
        let label = MessageId::new("inspector-direction");
        let direction = Angle::from_degrees(start.direction.degrees().rem_euclid(360.0));
        let turned = self.form.show(
            ui,
            label,
            Some(direction),
            -Angle::FULL_TURN..=Angle::FULL_TURN,
        );

        if x.is_none() && y.is_none() && turned.is_none() {
            return None;
        }
        let mut target = start;
        target.position.x = x.map_or(target.position.x, Length::millimetres);
        target.position.y = y.map_or(target.position.y, Length::millimetres);
        target.direction = turned.unwrap_or(target.direction);
        Some(Edit::Move {
            pieces: self.ids(),
            movement: Placement::aligning(start, target),
        })
    }

    fn ids(&self) -> BTreeSet<ObjectId> {
        self.objects.iter().map(|object| object.id()).collect()
    }
}
