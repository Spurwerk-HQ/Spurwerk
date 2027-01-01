// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the canvas draws over the plan while the user works on it.

use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Ui;
use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Placement;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_track::api::DrawingShape;
use spwk_track::api::Insulation;
use spwk_ui_kit::api::is_focus_visible;
use spwk_ui_kit::api::paint_focus_ring;

use super::PlanCanvas;
use super::PlanView;
use crate::camera::Camera;
use crate::figure::Figure;
use crate::gesture::Gesture;
use crate::gesture::Held;
use crate::gesture::Snapping;
use crate::grid_view::GridSnap;
use crate::height_marks::HeightTexts;
use crate::look::DrawnLook;
use crate::marks::Marks;
use crate::selection::Selection;
use crate::tool::Tool;
use crate::view_points::ViewPoints;

impl PlanCanvas {
    pub(super) fn paint_marks(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
        selection: &Selection,
    ) {
        let mut marks = Marks {
            painter: ui.painter_at(response.rect),
            kit: view.kit,
            camera,
            view: response.rect,
            points: ViewPoints::default(),
        };
        let held = self
            .gesture
            .and_then(|gesture| held(ui, view, gesture, camera, selection));
        let movement = held.map_or(Placement::IDENTITY, |held| held.movement);
        let seen = camera.seen(response.rect.size());
        self.paint_insulation(view, &mut marks, seen);
        self.paint_symbols(view, &mut marks, seen);
        self.paint_heights(view, &marks, seen);
        // What the user works on is seen however much the plan holds.
        marks.points = ViewPoints::default();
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
        let placeholders = selection.objects().iter();
        for placeholder in placeholders.filter_map(|id| self.plan.placeholder(*id)) {
            marks.outline_of_placeholder(placeholder, movement);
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
        self.paint_hand(ui, view, response, &mut marks);
        match self.tool {
            Tool::Draw => self.paint_drawn(ui, view, response, &mut marks),
            Tool::Annotate(_) => self.paint_annotated(ui, view, response, &mut marks),
            Tool::Measure(_) => self.paint_measurement(ui, view, response, &mut marks),
            Tool::Select => self.paint_bent(ui, view, &mut marks),
            Tool::Cut => {}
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
        let least = match self.plan.piece(id) {
            Some(_) => 0.0,
            None => view.kit.length(LengthToken::SizeIconSmall),
        };
        Some(camera.place_of(self.plan.extent(id)?, seen, least))
    }

    /// The placeholders and the drawing objects, which lie over the track.
    fn paint_symbols(&self, view: PlanView<'_>, marks: &mut Marks<'_>, seen: Bounds) {
        // Symbols and figures reach beyond the shape itself.
        let more = marks
            .camera
            .reach(view.kit.length(LengthToken::SizeTargetMin));
        marks.placeholders(self.plan.placeholders_in(seen.grown(more)));
        for annotation in self.plan.annotations_in(seen.grown(more)) {
            let figures = |length| view.translator.length_with_unit(length, view.lengths);
            for (figure, look) in annotation.object.figures().zip(&annotation.looks) {
                marks.drawing(figure.shape, *look, figures);
            }
        }
    }

    fn paint_heights(&self, view: PlanView<'_>, marks: &Marks<'_>, seen: Bounds) {
        if let Some(heights) = view.heights {
            let texts = HeightTexts {
                track: view.project.track(),
                heights,
                translator: view.translator,
                lengths: view.lengths,
            };
            marks.heights(&self.plan, texts, seen);
        }
    }

    /// The place on the track to which a drawing object draws the pointer at `point`: a free endpoint,
    /// or for a dimension line whatever it can measure.
    fn caught(
        &self,
        view: PlanView<'_>,
        snapping: Snapping,
        figure: Figure,
        point: DVec2,
    ) -> Option<DVec2> {
        let (track, reach) = (view.project.track(), snapping.reach?);
        if figure == Figure::Dimension {
            return self.plan.measured_place(track, point, reach.millimetres());
        }
        let (_, end) = track.open_end_near(point, reach)?;
        Some(end.position)
    }

    /// Where a drawing object begins or ends that is drawn to `point`: on the track nearby, or else at
    /// the next dot.
    pub(super) fn annotated_to(
        &self,
        view: PlanView<'_>,
        snapping: Snapping,
        figure: Figure,
        point: DVec2,
    ) -> DVec2 {
        let caught = self.caught(view, snapping, figure, point);
        caught.unwrap_or_else(|| snapping.on_grid(point))
    }

    /// The drawing object that the drag draws, or the free endpoint where a drag would begin.
    fn paint_annotated(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        marks: &mut Marks<'_>,
    ) {
        let Tool::Annotate(figure) = self.tool else {
            return;
        };
        let snapping = snapping(ui, view, marks.camera);
        let ring = |marks: &Marks<'_>, point| {
            if let Some(place) = self.caught(view, snapping, figure, point) {
                marks.snap_ring(place);
            }
        };
        let pointer = response.hover_pos();
        if let Some(pointer) = pointer {
            ring(marks, marks.camera.to_plan(pointer, response.rect));
        }
        let Some(Gesture::Annotate { figure, from, to }) = self.gesture else {
            return;
        };
        ring(marks, from);
        let [from, to] = [from, to].map(|at| self.annotated_to(view, snapping, figure, at));
        let shape = figure.shape(from, to);
        if !shape.is_valid() {
            return;
        }
        let colour = view.kit.colour(ColourToken::SelectionIndicator);
        let figures = |length| view.translator.length_with_unit(length, view.lengths);
        marks.drawing(&shape, DrawnLook::usual(colour), figures);
        if let Some(pointer) = ui.pointer_latest_pos() {
            marks.label(pointer, annotated_text(&shape, view));
        }
    }

    /// The insulated joints between the pieces that are drawn.
    fn paint_insulation(&self, view: PlanView<'_>, marks: &mut Marks<'_>, seen: Bounds) {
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
    let grid = match view.grid.snap {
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
        DrawingShape::Path(_)
        | DrawingShape::Text(_)
        | DrawingShape::Note(_)
        | DrawingShape::Marker(_)
        | DrawingShape::Group(_) => String::new(),
    }
}
