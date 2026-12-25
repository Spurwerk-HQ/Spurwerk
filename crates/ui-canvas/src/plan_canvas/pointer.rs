// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the pointer does on the canvas (design system 14 §3 and §4).

use eframe::egui::CursorIcon;
use eframe::egui::PointerButton;
use eframe::egui::Response;
use eframe::egui::Ui;
use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Placement;
use spwk_project::api::Command;
use spwk_shared_kernel::api::Length;
use spwk_theme::api::LengthToken;
use spwk_track::api::Cutting;
use spwk_track::api::EndpointRef;
use spwk_track::api::Source;
use spwk_ui_kit::api::MenuPlace;

use super::PlanAccess;
use super::PlanCanvas;
use super::PlanRequest;
use super::PlanView;
use super::feedback;
use crate::camera::Camera;
use crate::gesture::Gesture;
use crate::markers;
use crate::navigation;
use crate::selection::Selection;
use crate::tool::Tool;

impl PlanCanvas {
    /// Selects, draws, cuts or moves with the pointer.
    pub(super) fn follow_pointer(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
        selection: &mut Selection,
    ) -> Option<PlanRequest> {
        let is_panning = navigation::is_panning(ui, response);
        if is_panning {
            self.has_panned = true;
            ui.set_cursor_icon(CursorIcon::Grabbing);
            return None;
        }
        let reach = camera.reach(view.kit.length(LengthToken::SizeTargetMin) / 2.0);
        let is_adding = ui.input(|input| input.modifiers.command || input.modifiers.shift);
        let place = response.interact_pointer_pos();
        let place = place.map(|at| camera.to_plan(at, response.rect));
        if response.is_pointer_button_down_on() || response.clicked_by(PointerButton::Primary) {
            response.request_focus();
        }
        if response.hovered() && self.tool != Tool::Select {
            ui.set_cursor_icon(self.tool.pointer());
        }
        if self.tool == Tool::Select {
            let hovered = response.hover_pos();
            let hovered = hovered.map(|at| camera.to_plan(at, response.rect));
            if hovered.is_some_and(|at| handle_at(view, selection, at, reach).is_some()) {
                ui.set_cursor_icon(CursorIcon::Crosshair);
            }
        }
        if response.clicked_by(PointerButton::Primary) {
            if self.tool == Tool::Cut {
                return self.cut(view, place?, reach);
            }
            if let Tool::Annotate(figure) = self.tool {
                let is_placed = can_add(view) && !figure.is_drawn();
                let snapping = feedback::snapping(ui, view, camera);
                let at = self.annotated_to(view, snapping, figure, place?);
                return is_placed.then_some(PlanRequest::Annotate(figure, at));
            }
            let markers = markers::in_view(view.findings, view.kit, camera, response.rect);
            let pointer = response.interact_pointer_pos().filter(|_| !is_adding);
            if let Some(finding) = pointer.and_then(|at| markers::finding_at(&markers, at)) {
                return Some(PlanRequest::OpenFinding(finding));
            }
            match place.and_then(|at| self.plan.object_at(at, reach)) {
                Some(object) if is_adding => selection.toggle(object),
                Some(object) => selection.choose(object),
                None if is_adding => {}
                None => selection.clear(),
            }
            return None;
        }
        if response.drag_started_by(PointerButton::Primary) {
            let pressed = ui.input(|input| input.pointer.press_origin());
            let from = camera.to_plan(pressed?, response.rect);
            self.gesture = self.begin(view, selection, from, reach);
        }
        let gesture = self.gesture?.follow(place?);
        if !response.drag_stopped() {
            self.gesture = Some(gesture);
            return None;
        }
        self.gesture = None;
        match gesture {
            Gesture::Band { from, to } => {
                if !is_adding {
                    selection.clear();
                }
                let band = Bounds::around([from, to]);
                selection.add(band.into_iter().flat_map(|band| self.plan.objects_in(band)));
                None
            }
            Gesture::Draw { .. } | Gesture::Bend { .. } => {
                let drawn = self.drawn(ui, view, gesture, camera)?.ok()?;
                Self::draw(view, gesture, &drawn)
            }
            Gesture::Annotate { figure, from, to } => {
                let snapping = feedback::snapping(ui, view, camera);
                let [from, to] = [from, to].map(|at| self.annotated_to(view, snapping, figure, at));
                let shape = figure.shape(from, to);
                let layer = view.layer?;
                let is_seen = shape.is_valid();
                is_seen.then_some(PlanRequest::Edit(Command::Annotate { shape, layer }))
            }
            Gesture::Move { .. } => {
                let held = feedback::held(ui, view, gesture, camera, selection)?;
                (held.movement != Placement::IDENTITY).then(|| moving(selection, held.movement))
            }
        }
    }

    /// The context menu that the user asks for.
    ///
    /// What lies under the pointer becomes the selection unless it belongs to it, and without a
    /// selection the keyboard takes the object in focus. While the user holds or measures
    /// something, the selection stays.
    pub(super) fn ask_menu(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
        selection: &mut Selection,
    ) -> Option<PlanRequest> {
        let focused = selection.focused();
        let bounds = focused.and_then(|object| self.plan.extent(object));
        let bounds = bounds.map(|bounds| camera.place_of(bounds, response.rect, 0.0));
        let place = MenuPlace::asked(ui, response, bounds)?;
        response.request_focus();
        if self.hand.is_some() || self.measurement.is_some() {
            return Some(PlanRequest::Menu(place));
        }
        if let Some(at) = place.pointed() {
            let reach = camera.reach(view.kit.length(LengthToken::SizeTargetMin) / 2.0);
            let at = camera.to_plan(at, response.rect);
            match self.plan.object_at(at, reach) {
                Some(object) if selection.contains(object) => selection.focus(object),
                Some(object) => selection.choose(object),
                None => selection.clear(),
            }
        } else if let Some(focused) = focused.filter(|_| selection.objects().is_empty()) {
            selection.choose(focused);
        }
        Some(PlanRequest::Menu(place))
    }

    /// Cuts the piece at `place`.
    fn cut(&self, view: PlanView<'_>, place: DVec2, reach: f64) -> Option<PlanRequest> {
        let track = view.project.track();
        let piece = track.piece(self.plan.piece_at(place, reach)?)?;
        if view.access != PlanAccess::Editable || !track.is_editable(piece.id) {
            return None;
        }
        let is_whole = matches!(piece.source, Source::Article(_));
        Some(if is_whole && piece.only_way().is_some() {
            PlanRequest::CutArticle(piece.id, place)
        } else {
            PlanRequest::Edit(Command::Split {
                piece: piece.id,
                point: place.into(),
                cutting: Cutting::LooseTrack,
            })
        })
    }

    /// What a drag that starts at `from` does; an object there becomes the selection.
    fn begin(
        &self,
        view: PlanView<'_>,
        selection: &mut Selection,
        from: DVec2,
        reach: f64,
    ) -> Option<Gesture> {
        match self.tool {
            Tool::Select => {}
            Tool::Draw => {
                return can_add(view).then_some(Gesture::Draw { from, to: from });
            }
            Tool::Annotate(figure) => {
                let can_draw = can_add(view) && figure.is_drawn();
                let to = from;
                return can_draw.then_some(Gesture::Annotate { figure, from, to });
            }
            Tool::Cut | Tool::Measure(_) => return None,
        }
        if let Some(end) = handle_at(view, selection, from, reach) {
            return Some(Gesture::Bend { end, to: from });
        }
        let Some(object) = self.plan.object_at(from, reach) else {
            return Some(Gesture::Band { from, to: from });
        };
        if !selection.contains(object) {
            selection.choose(object);
        }
        can_edit(view, selection).then_some(Gesture::Move { from, to: from })
    }
}

/// The handle at `place` by which the user can bend the only piece that is selected.
fn handle_at(
    view: PlanView<'_>,
    selection: &Selection,
    place: DVec2,
    reach: f64,
) -> Option<EndpointRef> {
    let mut chosen = selection.objects().iter();
    let (Some(piece), None) = (chosen.next(), chosen.next()) else {
        return None;
    };
    let track = view.project.track();
    let index = track.handle_near(*piece, place, Length::from_millimetres(reach))?;
    let is_editable = view.access == PlanAccess::Editable;
    is_editable.then_some(EndpointRef {
        piece: *piece,
        index,
    })
}

/// Whether the user can add something to the plan.
const fn can_add(view: PlanView<'_>) -> bool {
    matches!(view.access, PlanAccess::Editable) && view.layer.is_some()
}

/// Whether the user can change everything that is selected.
pub(super) fn can_edit(view: PlanView<'_>, selection: &Selection) -> bool {
    view.access == PlanAccess::Editable && selection.is_editable(view.project.track())
}

/// The movement of the selection.
pub(super) fn moving(selection: &Selection, movement: Placement) -> PlanRequest {
    PlanRequest::Edit(Command::Move {
        pieces: selection.objects().clone(),
        movement,
    })
}
