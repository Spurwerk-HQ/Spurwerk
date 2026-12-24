// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The view of the plan and what the user does in it (design system 14).

use std::mem;
use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::CursorIcon;
use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Memory;
use eframe::egui::PointerButton;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Placement;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_project::api::Command;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::hold_keys;
use spwk_ui_kit::api::is_focus_visible;
use spwk_ui_kit::api::paint_focus_ring;

use crate::camera::Camera;
use crate::camera::Zoom;
use crate::drawn_plan::DrawnPlan;
use crate::gesture::Gesture;
use crate::gesture::Held;
use crate::gesture::Snapping;
use crate::glide::Glide;
use crate::grid::Grid;
use crate::keyboard;
use crate::keyboard::HELD_KEYS;
use crate::keyboard::KeyAction;
use crate::keyboard::Reach;
use crate::look::Look;
use crate::marks::Marks;
use crate::navigation;
use crate::navigation::Wheel;
use crate::nodes;
use crate::nodes::NodeAction;
use crate::nodes::Nodes;
use crate::painting;
use crate::painting::Ground;
use crate::painting::View;
use crate::selection::Selection;

#[cfg(test)]
mod tests;

/// The distance of the dots.
const GRID_SPACING: Length = Length::from_millimetres(50.0);

/// What the canvas shows and how.
#[derive(Clone, Copy, Debug)]
pub struct PlanView<'a> {
    /// The look.
    pub kit: &'a Kit,
    /// The language.
    pub translator: &'a Translator,
    /// The Project whose plan is shown.
    pub project: &'a Arc<Project>,
    /// What the mouse wheel does.
    pub wheel: Wheel,
    /// Whether the user can change the plan.
    pub access: PlanAccess,
}

/// Whether the user can change the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanAccess {
    /// Yes.
    Editable,
    /// The user can only look at it.
    ReadOnly,
}

/// What the user wants beyond the canvas.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum PlanRequest {
    /// Changes the Project.
    Edit(Command),
    /// Goes on with the selection in the inspector.
    Inspect,
}

/// The plan of the layout as the user sees it, kept from frame to frame.
#[derive(Debug, Default)]
pub struct PlanCanvas {
    plan: DrawnPlan,
    /// `None` until the first frame, which shows the whole layout.
    camera: Option<Camera>,
    zoom: Option<Zoom>,
    glide: Option<Glide>,
    gesture: Option<Gesture>,
    /// Whether Space, while held, pushed the plan, so that its release selects nothing.
    has_panned: bool,
    /// The widget of the last frame.
    id: Option<Id>,
}

impl PlanCanvas {
    /// Whether the keyboard acts on the plan.
    #[must_use]
    pub fn has_focus(&self, context: &Context) -> bool {
        let focused = context.memory(Memory::focused);
        focused.is_some() && focused == self.id
    }
    /// Starts a zoom command, which the next frame carries out.
    pub const fn zoom(&mut self, zoom: Zoom) {
        self.zoom = Some(zoom);
    }

    /// Shows all of another Project in the next frame.
    pub fn show_all(&mut self) {
        self.camera = None;
        self.glide = None;
        self.gesture = None;
    }

    /// Fills the rest of `ui` with the plan and follows what the user does in it.
    ///
    /// `selection` holds only objects of the Project.
    #[must_use = "the caller does what the user wants"]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        view: PlanView<'_>,
        selection: &mut Selection,
    ) -> Option<PlanRequest> {
        let id = ui.make_persistent_id("plan-canvas");
        self.id = Some(id);
        let (_, rect) = ui.allocate_space(ui.available_size());
        let scrolled = nodes::asked_scroll(ui, id, rect.size());
        let response = ui.interact(rect, id, Sense::click_and_drag());
        self.plan
            .update(view.project, Look::of(view.project, view.kit));

        let mut camera = self.navigate(ui, view, &response).panned(scrolled);
        let mut request = self.follow_pointer(ui, view, &response, camera, selection);
        if response.has_focus() {
            hold_keys(ui, response.id, HELD_KEYS);
            let (after, asked) = self.follow_keys(ui, view, rect, camera, selection);
            camera = after;
            request = request.or(asked);
        }
        self.paint(ui, view, rect, camera);
        self.paint_marks(ui, view, &response, camera, selection);
        let nodes = Nodes {
            translator: view.translator,
            project: view.project,
            plan: &self.plan,
            camera,
            selection,
        };
        match nodes.show(ui, &response) {
            Some(NodeAction::Focus(piece)) => {
                selection.focus(piece);
                response.request_focus();
            }
            Some(NodeAction::Choose(piece)) => selection.choose(piece),
            None => {}
        }
        if self.camera != Some(camera) {
            self.camera = Some(camera);
            ui.request_repaint();
        }
        request
    }

    /// The camera after what the user did with the pointer and the zoom commands.
    fn navigate(&mut self, ui: &Ui, view: PlanView<'_>, response: &Response) -> Camera {
        let size = response.rect.size();
        let bounds = self.plan.bounds();
        let mut camera = self.camera.unwrap_or_else(|| {
            let fitting = bounds.map(|bounds| Camera::fitting(bounds, size));
            fitting.unwrap_or_default()
        });
        if let Some(zoom) = self.zoom.take() {
            let wanted = camera.zoomed(zoom, bounds, size);
            if zoom == Zoom::Fit {
                self.glide = Some(Glide::new(ui, camera, wanted));
            } else {
                camera = wanted;
                self.glide = None;
            }
        }
        if let Some(glide) = self.glide {
            let (on_the_way, has_arrived) = glide.camera(ui, view.kit);
            camera = on_the_way;
            if has_arrived {
                self.glide = None;
            }
        }
        let after = navigation::follow(ui, response, camera, view.wheel);
        if after != camera {
            self.glide = None;
        }
        after
    }

    fn follow_pointer(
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
        if response.clicked_by(PointerButton::Primary) {
            match place.and_then(|at| self.plan.piece_at(at, reach)) {
                Some(piece) if is_adding => selection.toggle(piece),
                Some(piece) => selection.choose(piece),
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
                selection.add(band.into_iter().flat_map(|band| self.plan.pieces_in(band)));
                None
            }
            Gesture::Move { .. } => {
                let held = held(ui, view, gesture, camera, selection)?;
                (held.movement != Placement::IDENTITY).then(|| moving(selection, held.movement))
            }
        }
    }

    /// What a drag that starts at `from` does; a piece there becomes the selection.
    fn begin(
        &self,
        view: PlanView<'_>,
        selection: &mut Selection,
        from: glam::DVec2,
        reach: f64,
    ) -> Option<Gesture> {
        let Some(piece) = self.plan.piece_at(from, reach) else {
            return Some(Gesture::Band { from, to: from });
        };
        if !selection.contains(piece) {
            selection.choose(piece);
        }
        can_edit(view, selection).then_some(Gesture::Move { from, to: from })
    }

    fn follow_keys(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        rect: Rect,
        camera: Camera,
        selection: &mut Selection,
    ) -> (Camera, Option<PlanRequest>) {
        if selection.focused().is_none()
            && let Some(first) = self.plan.first()
        {
            selection.focus(first);
        }
        if ui.input(|input| input.key_released(Key::Space)) && !mem::take(&mut self.has_panned) {
            if let Some(focused) = selection.focused() {
                selection.toggle(focused);
            }
            return (camera, None);
        }
        match keyboard::read(ui) {
            Some(KeyAction::Go(direction, reach)) => {
                let focused = selection.focused();
                let next = focused.and_then(|from| self.plan.next(from, direction));
                let Some(next) = next else {
                    return (camera, None);
                };
                if reach == Reach::Selection {
                    selection.add(focused.into_iter().chain([next]));
                }
                selection.focus(next);
                let bounds = self.plan.piece(next).map(|placed| placed.bounds);
                let camera = bounds.map(|bounds| camera.revealing(bounds, rect.size()));
                (camera.unwrap_or(self.camera.unwrap_or_default()), None)
            }
            Some(KeyAction::Nudge(distance)) => {
                let movement = Placement::new(distance, Angle::ZERO);
                let request = can_edit(view, selection).then(|| moving(selection, movement));
                (camera, request)
            }
            Some(KeyAction::Remove) => {
                let removal = || Command::Remove(selection.objects().clone());
                let request = can_edit(view, selection).then(|| PlanRequest::Edit(removal()));
                (camera, request)
            }
            Some(KeyAction::Inspect) => {
                if let Some(focused) = selection
                    .focused()
                    .filter(|_| selection.objects().is_empty())
                {
                    selection.choose(focused);
                }
                (camera, Some(PlanRequest::Inspect))
            }
            Some(KeyAction::Cancel) => {
                if self.gesture.take().is_none() {
                    selection.clear();
                }
                (camera, None)
            }
            None => (camera, None),
        }
    }

    fn paint(&self, ui: &Ui, view: PlanView<'_>, rect: Rect, camera: Camera) {
        let colour = |token: ColourToken| view.kit.colour(token).to_array();
        let ground = Ground {
            background: colour(ColourToken::CanvasBackground),
            minor_dots: colour(ColourToken::CanvasGridMinor),
            major_dots: colour(ColourToken::CanvasGridMajor),
        };
        let grid = Grid::new(GRID_SPACING, camera.centre, camera.scale);
        let view = View {
            rect,
            camera,
            pixels_per_point: ui.pixels_per_point(),
        };
        let shape = painting::shape(&self.plan, ground, grid, view);
        ui.painter_at(rect).add(shape);
    }

    fn paint_marks(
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
        if let Some(Gesture::Band { from, to }) = self.gesture {
            marks.band(from, to);
        }
        if let Some(held) = held {
            if let Some(joint) = held.joint {
                marks.snap_ring(joint.at);
            }
            if let Some(pointer) = ui.pointer_latest_pos() {
                marks.label(pointer, held_text(held, view.translator));
            }
        }
        if response.has_focus() && is_focus_visible(ui) {
            let focused = selection.focused().and_then(|id| self.plan.piece(id));
            let place = focused.map_or(response.rect, |placed| {
                let corners = [placed.bounds.least(), placed.bounds.greatest()];
                let corners = corners.map(|corner| camera.to_screen(corner, response.rect));
                Rect::from_two_pos(corners[0], corners[1])
            });
            paint_focus_ring(ui, view.kit, place);
        }
    }
}

/// Where a gesture holds the selection.
fn held(
    ui: &Ui,
    view: PlanView<'_>,
    gesture: Gesture,
    camera: Camera,
    selection: &Selection,
) -> Option<Held> {
    let snapping = if ui.input(|input| input.modifiers.alt) {
        Snapping::Off
    } else {
        let reach = view.kit.length(LengthToken::SizeTargetMin) / 2.0;
        Snapping::Within(Length::from_millimetres(camera.reach(reach)))
    };
    gesture.held(view.project.track(), selection.objects(), snapping)
}

fn can_edit(view: PlanView<'_>, selection: &Selection) -> bool {
    let track = view.project.track();
    let mut objects = selection.objects().iter();
    view.access == PlanAccess::Editable
        && !selection.objects().is_empty()
        && objects.all(|object| track.is_editable(*object))
}

fn moving(selection: &Selection, movement: Placement) -> PlanRequest {
    PlanRequest::Edit(Command::Move {
        pieces: selection.objects().clone(),
        movement,
    })
}

/// How far held pieces have moved, or by which angle they turn and which gap closes where they
/// join.
fn held_text(held: Held, translator: &Translator) -> String {
    let number = |value: f64| Number { value, decimals: 1 };
    let Held { movement, joint } = held;
    let Some(joint) = joint else {
        let values = Arguments::new()
            .number("right", number(movement.offset().x))
            .number("up", number(movement.offset().y));
        return translator.text_with(MessageId::new("plan-movement"), &values);
    };
    let values = Arguments::new()
        .number("angle", number(movement.rotation().normalised().degrees()))
        .number("gap", number(joint.gap.millimetres()));
    translator.text_with(MessageId::new("plan-joint"), &values)
}
