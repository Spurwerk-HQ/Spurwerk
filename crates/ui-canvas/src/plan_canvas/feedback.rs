// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the canvas draws over the plan while the user works on it.

use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Ui;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Shape;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_track::api::DrawingShape;
use spwk_track::api::DrawnTrack;
use spwk_track::api::Insulation;
use spwk_track::api::Undrawn;
use spwk_ui_kit::api::is_focus_visible;
use spwk_ui_kit::api::paint_focus_ring;

use super::PlanCanvas;
use super::PlanView;
use crate::camera::Camera;
use crate::gesture::Gesture;
use crate::gesture::GridSnap;
use crate::gesture::Held;
use crate::gesture::Snapping;
use crate::marks::Marks;
use crate::selection::Selection;
use crate::tool::Tool;

impl PlanCanvas {
    pub(super) fn paint_marks(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
        selection: &Selection,
    ) {
        let marks = Marks {
            painter: ui.painter_at(response.rect),
            kit: view.kit,
            camera,
            view: response.rect,
        };
        let held = self
            .gesture
            .and_then(|gesture| held(ui, view, gesture, camera, selection));
        let movement = held.map_or(Placement::IDENTITY, |held| held.movement);
        let seen = camera.seen(response.rect.size());
        self.paint_insulation(view, &marks, seen);
        self.paint_annotations(view, &marks, seen);
        for curve in view.preview {
            marks.outline_of_curve(curve, self.plan.new_half_width());
        }
        let chosen = selection.objects().iter();
        let chosen: Vec<_> = chosen
            .filter_map(|id| self.plan.piece(*id))
            .filter(|placed| held.is_some() || placed.bounds.meets(seen))
            .collect();
        for placed in &chosen {
            marks.outline(&placed.drawn.piece, placed.half_width(), movement);
        }
        for placed in &chosen {
            marks.handles(&placed.drawn.piece, movement);
        }
        let annotations = selection.objects().iter();
        for annotation in annotations.filter_map(|id| self.plan.annotation(*id)) {
            marks.outline_of_drawing(&annotation.object.shape, movement);
        }
        if let Some(Gesture::Band { from, to }) = self.gesture {
            marks.band(from, to);
        }
        if let Some(held) = held {
            if let Some(joint) = held.joint {
                marks.snap_ring(joint.at);
            }
            if let Some(pointer) = ui.pointer_latest_pos() {
                marks.label(pointer, held_text(held, view));
            }
        }
        self.paint_hand(ui, view, response, &marks);
        match self.tool {
            Tool::Draw => self.paint_drawn(ui, view, response, &marks),
            Tool::Annotate(_) => self.paint_annotated(ui, view, response, &marks),
            Tool::Measure(_) => self.paint_measurement(ui, view, response, &marks),
            Tool::Select | Tool::Cut => {}
        }
        if response.has_focus()
            && is_focus_visible(ui)
            && self.hand.is_none()
            && self.measurement.is_none()
        {
            let focused = selection.focused();
            let place = focused.and_then(|id| self.place(id, view, camera, response.rect));
            let place = place.unwrap_or(response.rect);
            paint_focus_ring(ui, view.kit, place);
        }
    }

    /// Where an object lies on the screen.
    fn place(&self, id: ObjectId, view: PlanView<'_>, camera: Camera, seen: Rect) -> Option<Rect> {
        if let Some(annotation) = self.plan.annotation(id) {
            let symbol = view.kit.length(LengthToken::SizeIconSmall);
            return Some(annotation.place(camera, seen, symbol));
        }
        let bounds = self.plan.extent(id)?;
        let corners = [bounds.least(), bounds.greatest()];
        let [one, other] = corners.map(|corner| camera.to_screen(corner, seen));
        Some(Rect::from_two_pos(one, other))
    }

    /// The drawing objects, which lie over the track.
    fn paint_annotations(&self, view: PlanView<'_>, marks: &Marks<'_>, seen: Bounds) {
        // Symbols and figures reach beyond the shape itself.
        let more = marks
            .camera
            .reach(view.kit.length(LengthToken::SizeTargetMin));
        for annotation in self.plan.annotations_in(seen.grown(more)) {
            let figures = |length| view.translator.length_with_unit(length, view.lengths);
            marks.drawing(&annotation.object.shape, annotation.colour, figures);
        }
    }

    /// The drawing object that the drag draws, or the free endpoint where a drag would begin.
    fn paint_annotated(&self, ui: &Ui, view: PlanView<'_>, response: &Response, marks: &Marks<'_>) {
        let track = view.project.track();
        let snapping = snapping(ui, view, marks.camera);
        let ring = |point| {
            if let Some((_, end)) = track.open_end_near(point, snapping.reach()) {
                marks.snap_ring(end.position);
            }
        };
        let pointer = response.hover_pos();
        if let Some(pointer) = pointer {
            ring(marks.camera.to_plan(pointer, response.rect));
        }
        let Some(Gesture::Annotate { figure, from, to }) = self.gesture else {
            return;
        };
        ring(from);
        let [from, to] = [from, to].map(|point| snapping.annotated_to(track, point));
        let shape = figure.shape(from, to);
        if !shape.is_valid() {
            return;
        }
        let colour = view.kit.colour(ColourToken::SelectionIndicator);
        let figures = |length| view.translator.length_with_unit(length, view.lengths);
        marks.drawing(&shape, colour, figures);
        if let Some(pointer) = ui.pointer_latest_pos() {
            marks.label(pointer, annotated_text(&shape, view));
        }
    }

    /// The insulated joints between the pieces that are drawn.
    fn paint_insulation(&self, view: PlanView<'_>, marks: &Marks<'_>, seen: Bounds) {
        let track = view.project.track();
        for connection in track.connections() {
            let insulation = connection.insulation();
            if insulation == Insulation::None {
                continue;
            }
            let [first, _] = connection.ends();
            let place = self.plan.piece(first.piece).zip(track.endpoint(first));
            if let Some((placed, end)) = place.filter(|(placed, _)| placed.bounds.meets(seen)) {
                marks.insulation(end, insulation, placed.half_gauge());
            }
        }
    }

    /// The track that the drag draws, or the open endpoint where a drag would begin.
    fn paint_drawn(&self, ui: &Ui, view: PlanView<'_>, response: &Response, marks: &Marks<'_>) {
        let track = view.project.track();
        let snapping = snapping(ui, view, marks.camera);
        let reach = snapping.reach();
        let Some(Gesture::Draw { from, to }) = self.gesture else {
            let pointer = response.hover_pos();
            let place = pointer.map(|at| marks.camera.to_plan(at, response.rect));
            if let Some((_, end)) = place.and_then(|at| track.open_end_near(at, reach)) {
                marks.snap_ring(end.position);
            }
            return;
        };
        let [from, to] = [from, to].map(|point| snapping.drawn_to(track, point));
        let minimum = view.project.settings().minimum_radius();
        let drawn = match track.draw(from, to, reach, minimum) {
            Ok(drawn) => drawn,
            Err(reason) => {
                if let Some(pointer) = ui.pointer_latest_pos() {
                    marks.label(pointer, undrawn_text(reason, view));
                }
                return;
            }
        };
        marks.outline_of_curve(&drawn.curve, self.plan.new_half_width());
        for end in [drawn.start, drawn.end].into_iter().flatten() {
            if let Some(end) = track.endpoint(end) {
                marks.snap_ring(end.position);
            }
        }
        if let Some(pointer) = ui.pointer_latest_pos() {
            marks.label(pointer, drawn_text(&drawn, view));
        }
    }
}

/// Where a gesture holds the selection.
pub(super) fn held(
    ui: &Ui,
    view: PlanView<'_>,
    gesture: Gesture,
    camera: Camera,
    selection: &Selection,
) -> Option<Held> {
    let snapping = snapping(ui, view, camera);
    gesture.held(view.project.track(), selection.objects(), snapping)
}

/// What draws track to it: endpoints that are near and, where the user wants it, the dots of the
/// grid; Alt switches both off.
pub(super) fn snapping(ui: &Ui, view: PlanView<'_>, camera: Camera) -> Snapping {
    if ui.input(|input| input.modifiers.alt) {
        return Snapping::OFF;
    }
    let reach = view.kit.length(LengthToken::SizeTargetMin) / 2.0;
    let grid = match view.grid_snap {
        GridSnap::On => Some(view.project.settings().grid_spacing()),
        GridSnap::Off => None,
    };
    Snapping {
        reach: Some(Length::from_millimetres(camera.reach(reach))),
        grid,
    }
}

/// How far held pieces have moved, or by which angle they turn and which gap closes where they
/// join.
fn held_text(held: Held, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let length = |length| translator.length_with_unit(length, view.lengths);
    let Held { movement, joint } = held;
    let Some(joint) = joint else {
        let [right, up] = movement.offset().to_array();
        let [right, up] = [right, up].map(|way| length(Length::from_millimetres(way)));
        let values = Arguments::new().text("right", &right).text("up", &up);
        return translator.text_with(MessageId::new("plan-moved"), &values);
    };
    let angle = Number {
        value: movement.rotation().normalised().degrees(),
        decimals: 1,
    };
    let gap = length(joint.gap);
    let values = Arguments::new().number("angle", angle).text("gap", &gap);
    translator.text_with(MessageId::new("plan-joining"), &values)
}

/// The measures of the drawing object that is drawn.
fn annotated_text(shape: &DrawingShape, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let measure = |length| translator.length_with_unit(length, view.lengths);
    match shape {
        DrawingShape::Rectangle(frame) | DrawingShape::Ellipse(frame) => {
            let [width, height] = [frame.width, frame.height].map(measure);
            let values = Arguments::new()
                .text("width", &width)
                .text("height", &height);
            translator.text_with(MessageId::new("plan-drawn-frame"), &values)
        }
        DrawingShape::Line([from, to]) => measure(Length::from_millimetres(from.distance(*to))),
        DrawingShape::Dimension(dimension) => measure(dimension.length()),
        DrawingShape::Text(_) | DrawingShape::Note(_) => String::new(),
    }
}

/// Why no track is drawn.
pub(super) fn undrawn_text(reason: Undrawn, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let minimum = view.project.settings().minimum_radius();
    match (reason, minimum) {
        (Undrawn::TooTight, Some(minimum)) => {
            let radius = translator.length_with_unit(minimum, view.lengths);
            let values = Arguments::new().text("radius", &radius);
            translator.text_with(MessageId::new("plan-drawn-too-tight"), &values)
        }
        (Undrawn::NoWay, _) | (Undrawn::TooTight, None) => {
            let id = MessageId::new("plan-drawn-no-way");
            translator.text(id).into_owned()
        }
    }
}

/// The measures of the track that is drawn.
pub(super) fn drawn_text(drawn: &DrawnTrack, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let measure = |length| translator.length_with_unit(length, view.lengths);
    let length = measure(drawn.curve.length());
    let degrees = |angle: Angle| Number {
        value: angle.normalised().degrees(),
        decimals: 1,
    };
    let (start, end) = (drawn.curve.start(), drawn.curve.end());
    if drawn.curve.shape() == Shape::Straight {
        let values = Arguments::new()
            .text("length", &length)
            .number("angle", degrees(start.direction));
        return translator.text_with(MessageId::new("plan-drawn-line"), &values);
    }
    let radius = measure(drawn.curve.tightest().radius().unwrap_or(Length::ZERO));
    let values = Arguments::new()
        .text("length", &length)
        .text("radius", &radius)
        .number("angle", degrees(end.direction - start.direction));
    translator.text_with(MessageId::new("plan-drawn-bend"), &values)
}
