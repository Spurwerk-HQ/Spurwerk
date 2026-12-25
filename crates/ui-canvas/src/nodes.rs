// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan for assistive technology (design system 14 §6).

use std::borrow::Cow;

use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::Vec2;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::LengthToken;
use spwk_track::api::DrawingShape;
use spwk_track::api::EndpointRef;
use spwk_track::api::Object;
use spwk_ui_kit::api::has_assistive_technology;

use crate::annotations::Annotation;
use crate::camera::Camera;
use crate::drawn_plan::DrawnPlan;
use crate::drawn_plan::Placed;
use crate::finding_text::marker_name;
use crate::markers::Marker;
use crate::object_name::object_name;
use crate::object_name::object_state;
use crate::piece_name::piece_name;
use crate::plan_canvas::PlanView;
use crate::selection::Selection;

/// How far a scroll action pushes the plan, as a share of the view.
const SCROLL_STEP: f32 = 0.5;

/// The scroll actions and the way each pushes the plan.
const SCROLLS: [(Action, Vec2); 4] = [
    (Action::ScrollLeft, Vec2::RIGHT),
    (Action::ScrollRight, Vec2::LEFT),
    (Action::ScrollUp, Vec2::DOWN),
    (Action::ScrollDown, Vec2::UP),
];

/// What the nodes tell of.
pub(crate) struct Nodes<'a> {
    pub(crate) view: PlanView<'a>,
    pub(crate) plan: &'a DrawnPlan,
    pub(crate) markers: &'a [Marker],
    pub(crate) camera: Camera,
    pub(crate) selection: &'a Selection,
    pub(crate) motion: Motion,
}

/// Whether the view moves over the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Motion {
    /// Every object in view is described.
    Resting,
    /// Only the focused object is, because the places of all of them change with every frame.
    Moving,
}

/// What assistive technology asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum NodeAction {
    Focus(ObjectId),
    Choose(ObjectId),
    /// Joins the free end.
    Join(EndpointRef),
    /// Opens the finding at this place in the list.
    Open(usize),
}

impl Nodes<'_> {
    /// Describes the canvas with the objects and markers in view; returns what was asked of them.
    pub(crate) fn show(&self, ui: &mut Ui, canvas: &Response) -> Option<NodeAction> {
        let name = self.name();
        canvas.widget_info(|| WidgetInfo::labeled(Role::GraphicsDocument, true, &*name));
        if !has_assistive_technology(ui) {
            return None;
        }
        let holder = UiBuilder::new()
            .id_salt("pieces")
            .max_rect(canvas.rect)
            .accessibility_parent(canvas.id);
        let mut child = ui.new_child(holder);
        child.set_clip_rect(canvas.rect);
        let mut asked = None;
        let seen = self.camera.seen(canvas.rect.size());
        let is_described =
            |id| self.motion == Motion::Resting || self.selection.focused() == Some(id);
        for placed in self.plan.near(seen) {
            if is_described(placed.drawn.piece.id) {
                asked = asked.or(self.show_piece(&child, canvas, placed));
                asked = asked.or(self.show_ends(&child, canvas, placed));
            }
        }
        for annotation in self.plan.annotations_in(seen) {
            if is_described(annotation.object.id) {
                asked = asked.or(self.show_annotation(&child, canvas, annotation));
            }
        }
        for placeholder in self.plan.placeholders_in(seen) {
            if is_described(placeholder.piece.id) {
                let symbol = self.view.kit.length(LengthToken::SizeIconSmall);
                let place = self
                    .camera
                    .place_of(placeholder.bounds, canvas.rect, symbol);
                let object = Object::Piece(&placeholder.piece);
                asked = asked.or(self.show_object(&child, canvas, object, place));
            }
        }
        if self.motion == Motion::Resting {
            for marker in self.markers {
                asked = asked.or(self.show_marker(&child, canvas, marker));
            }
        }
        self.show_canvas(ui, canvas);
        asked
    }

    /// The name of the plan with the layer that takes new track.
    fn name(&self) -> Cow<'_, str> {
        let translator = self.view.translator;
        let track = self.view.project.track();
        let Some(layer) = self.view.layer.and_then(|layer| track.layer(layer)) else {
            return translator.text(MessageId::new("plan-canvas"));
        };
        let number = layer.id.number().to_string();
        let name = if layer.name.is_empty() {
            &number
        } else {
            &layer.name
        };
        let layer = Arguments::new().text("layer", name);
        translator
            .text_with(MessageId::new("plan-canvas-on-layer"), &layer)
            .into()
    }

    fn show_canvas(&self, ui: &Ui, canvas: &Response) {
        let focused = self.selection.focused().map(|id| node_id(canvas, id));
        let focused = focused.filter(|id| ui.has_accesskit_node(*id));
        ui.accesskit_node_builder(canvas.id, |node| {
            for (action, _) in SCROLLS {
                node.add_action(action);
            }
            if let Some(focused) = focused {
                node.set_active_descendant(focused.accesskit_id());
            }
        });
    }

    fn show_piece(&self, ui: &Ui, canvas: &Response, placed: &Placed) -> Option<NodeAction> {
        let place = self.camera.place_of(placed.bounds, canvas.rect, 0.0);
        self.show_object(ui, canvas, Object::Piece(&placed.drawn.piece), place)
    }

    /// Describes a drawing object with what it says.
    fn show_annotation(
        &self,
        ui: &Ui,
        canvas: &Response,
        annotation: &Annotation,
    ) -> Option<NodeAction> {
        let PlanView {
            kit,
            translator,
            lengths,
            ..
        } = self.view;
        let symbol = kit.length(LengthToken::SizeIconSmall);
        let place = self.camera.place_of(annotation.bounds, canvas.rect, symbol);
        let object = Object::Drawing(&annotation.object);
        let asked = self.show_object(ui, canvas, object, place);
        let value = match &annotation.object.shape {
            DrawingShape::Dimension(dimension) => {
                translator.length_with_unit(dimension.length(), lengths)
            }
            DrawingShape::Text(label) => label.text.clone(),
            DrawingShape::Note(note) => note.text.clone(),
            DrawingShape::Marker(marker) => marker.words(),
            DrawingShape::Group(group) => group.words(),
            DrawingShape::Line(_)
            | DrawingShape::Rectangle(_)
            | DrawingShape::Ellipse(_)
            | DrawingShape::Path(_) => return asked,
        };
        if !value.is_empty() {
            ui.accesskit_node_builder(node_id(canvas, object.id()), |node| node.set_value(value));
        }
        asked
    }

    /// Describes an object that lies at `place` on the screen.
    fn show_object(
        &self,
        ui: &Ui,
        canvas: &Response,
        object: Object<'_>,
        place: Rect,
    ) -> Option<NodeAction> {
        let id = node_id(canvas, object.id());
        let response = ui.interact(place, id, Sense::hover());
        let name = object_name(self.view.project, object, self.view.translator);
        response.widget_info(|| WidgetInfo::labeled(Role::GraphicsObject, true, &name));

        let is_selected = self.selection.contains(object.id());
        let state = object_state(object, is_selected, self.view.translator);
        ui.accesskit_node_builder(id, |node| {
            node.set_selected(is_selected);
            node.add_action(Action::Focus);
            node.add_action(Action::Click);
            if let Some(state) = state {
                node.set_description(state);
            }
        });
        if is_asked(ui, id, Action::Click) {
            Some(NodeAction::Choose(object.id()))
        } else {
            is_asked(ui, id, Action::Focus).then_some(NodeAction::Focus(object.id()))
        }
    }
    /// Describes the free ends of a piece.
    fn show_ends(&self, ui: &Ui, canvas: &Response, placed: &Placed) -> Option<NodeAction> {
        let PlanView {
            kit,
            project,
            translator,
            ..
        } = self.view;
        let piece = &placed.drawn.piece;
        let size = Vec2::splat(kit.length(LengthToken::SizeTargetMin));
        let mut asked = None;
        for (end, pose) in project.track().open_ends_of(piece.id) {
            let at = self.camera.to_screen(pose.position, canvas.rect);
            let id = canvas.id.with(("end", end.piece.number(), end.index.0));
            let response = ui.interact(Rect::from_center_size(at, size), id, Sense::hover());
            let angle = Number {
                value: pose.direction.normalised().degrees(),
                decimals: 1,
            };
            let name = piece_name(project, piece, translator);
            let values = Arguments::new().text("piece", &name).number("angle", angle);
            let name = translator.text_with(MessageId::new("plan-free-end"), &values);
            response.widget_info(|| WidgetInfo::labeled(Role::GraphicsSymbol, true, &name));
            ui.accesskit_node_builder(id, |node| node.add_action(Action::Click));
            if is_asked(ui, id, Action::Click) {
                asked = Some(NodeAction::Join(end));
            }
        }
        asked
    }

    fn show_marker(&self, ui: &Ui, canvas: &Response, marker: &Marker) -> Option<NodeAction> {
        let finding = self.view.findings.get(marker.finding)?;
        let id = canvas.id.with(("finding", marker.finding));
        let response = ui.interact(marker.rect, id, Sense::hover());
        let PlanView {
            project,
            translator,
            lengths,
            ..
        } = self.view;
        let name = marker_name(finding, project, translator, lengths);
        response.widget_info(|| WidgetInfo::labeled(Role::GraphicsSymbol, true, &name));
        ui.accesskit_node_builder(id, |node| node.add_action(Action::Click));
        is_asked(ui, id, Action::Click).then_some(NodeAction::Open(marker.finding))
    }
}

/// How far assistive technology pushes the plan in a view of `size`.
///
/// egui keeps these requests to itself once the canvas has a response.
pub(crate) fn asked_scroll(ui: &Ui, canvas: Id, size: Vec2) -> Vec2 {
    let asked = SCROLLS
        .iter()
        .filter(|(action, _)| is_asked(ui, canvas, *action));
    asked.fold(Vec2::ZERO, |sum, (_, way)| sum + *way * size * SCROLL_STEP)
}

fn node_id(canvas: &Response, piece: ObjectId) -> Id {
    canvas.id.with(("piece", piece.number()))
}

fn is_asked(ui: &Ui, id: Id, action: Action) -> bool {
    ui.input(|input| input.has_accesskit_action_request(id, action))
}
