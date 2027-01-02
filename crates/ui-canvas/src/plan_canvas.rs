// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The view of the plan and what the user does in it (design system 14).

use std::sync::Arc;
use std::time::Duration;

use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_l10n::api::Translator;
use spwk_plan_check::api::Finding;
use spwk_project::api::Command;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::ColourToken;
use spwk_track::api::Heights;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::MenuPlace;
use spwk_ui_kit::api::hold_keys;

use crate::camera::Camera;
use crate::camera::Zoom;
use crate::drawn_plan::DrawnPlan;
use crate::figure::Figure;
use crate::finding_text::marker_name;
use crate::gesture::Gesture;
use crate::glide::Glide;
use crate::gpu::CanvasKey;
use crate::grid::Grid;
use crate::grid_view::GridDots;
use crate::grid_view::GridView;
use crate::hand::Hand;
use crate::keyboard::HELD_KEYS;
use crate::look::Look;
use crate::markers;
use crate::measurement::Measurement;
use crate::navigation;
use crate::navigation::Wheel;
use crate::nodes;
use crate::nodes::Motion;
use crate::nodes::NodeAction;
use crate::nodes::Nodes;
use crate::painting;
use crate::painting::Ground;
use crate::painting::View;
use crate::plan_canvas::in_hand::HandOrder;
use crate::selection::Selection;
use crate::tool::Tool;

mod drawing;
mod feedback;
mod flex_in_hand;
mod in_hand;
mod keys;
mod measuring;
mod pointer;
#[cfg(test)]
mod tests;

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
    /// The unit in which labels give lengths.
    pub lengths: LengthUnit,
    /// The layer that takes new track, or `None` if every layer is locked or hidden.
    pub layer: Option<ObjectId>,
    /// How the dots of the grid are used.
    pub grid: GridView,
    /// The heights along the track, if the view shows them.
    pub heights: Option<&'a Heights>,
    /// What the checks found, the worst first.
    pub findings: &'a [Finding],
    /// Track that the user is about to lay in a dialog.
    pub preview: &'a [Curve],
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
    /// Opens the finding at this place in the list.
    OpenFinding(usize),
    /// Opens the context menu for the selection or for what the user holds.
    Menu(MenuPlace),
    /// Asks for the text of a new drawing object of this kind at this place.
    Annotate(Figure, DVec2),
    /// Asks whether to cut this article at this place.
    CutArticle(ObjectId, DVec2),
    /// Fits a turnout into a straight line.
    FitIn {
        /// The turnout.
        article: Arc<Article>,
        /// Where it is held.
        placement: Placement,
        /// A piece of the line.
        line: ObjectId,
    },
}

/// What is seen of a plan; at first all of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanPlace(Option<Camera>);

/// How long the view stands still before it counts as resting, in seconds: longer than the pause
/// between two turns of the wheel.
const REST: f64 = 0.2;

/// The plan of the layout as the user sees it, kept from frame to frame.
#[derive(Debug, Default)]
pub struct PlanCanvas {
    key: CanvasKey,
    plan: DrawnPlan,
    /// `None` until the first frame, which shows the whole layout.
    camera: Option<Camera>,
    /// When the view last moved, in seconds of egui's clock, until it has rested for a while.
    moved_at: Option<f64>,
    zoom: Option<Zoom>,
    glide: Option<Glide>,
    /// A place that the next frame brings into view.
    revealed: Option<DVec2>,
    gesture: Option<Gesture>,
    /// The length that the user types while drawing.
    typed: String,
    tool: Tool,
    /// The piece that the user is about to place.
    hand: Option<Hand>,
    hand_order: Option<HandOrder>,
    /// What the user measures while a tool for it is in use.
    measurement: Option<Measurement>,
    /// Whether Space, while held, pushed the plan, so that its release selects nothing.
    has_panned: bool,
    /// The widget of the last frame.
    id: Option<Id>,
}

impl PlanCanvas {
    /// The tool in use.
    #[must_use]
    pub const fn tool(&self) -> Tool {
        self.tool
    }

    /// Takes up another tool and drops what the last one was doing.
    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.gesture = None;
        self.hand = None;
        self.measurement = None;
    }

    /// Starts a zoom command, which the next frame carries out.
    pub const fn zoom(&mut self, zoom: Zoom) {
        self.zoom = Some(zoom);
    }

    /// Brings `place` into view in the next frame.
    pub const fn reveal(&mut self, place: DVec2) {
        self.revealed = Some(place);
    }

    /// What is seen of the plan, to come back to it.
    #[must_use]
    pub const fn seen_place(&self) -> PlanPlace {
        PlanPlace(self.camera)
    }

    /// Goes to a place in another Project and drops what the user was doing.
    pub fn go_to(&mut self, PlanPlace(camera): PlanPlace) {
        self.camera = camera;
        self.revealed = None;
        self.glide = None;
        self.gesture = None;
        self.hand = None;
        self.hand_order = None;
        self.measurement = None;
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
        self.type_length(ui);
        self.plan
            .update(view.project, Look::of(view.project, view.kit));

        let mut camera = self.navigate(ui, view, &response).panned(scrolled);
        camera = self.follow_hand_order(ui, view, selection, &response, camera);
        self.begin_measuring(ui, view, selection, camera);
        let mut request = if self.hand.is_some() {
            self.point_hand(ui, view, &response, camera)
        } else if self.measurement.is_some() {
            self.point_measurement(ui, view, &response, camera);
            None
        } else {
            self.follow_pointer(ui, view, &response, camera, selection)
        };
        if response.has_focus() {
            hold_keys(ui, response.id, HELD_KEYS);
            let (after, asked) = self.follow_keys(ui, view, &response, camera, selection);
            camera = after;
            request = request.or(asked);
        }
        request = request.or(self.ask_menu(ui, view, &response, camera, selection));
        self.paint(ui, view, rect, camera);
        let markers = markers::in_view(view.findings, view.kit, camera, rect);
        self.paint_marks(ui, view, &response, camera, selection);
        markers::paint(&markers, &ui.painter_at(rect), view.kit);
        let pointed = response.hover_pos();
        let pointed = pointed.and_then(|at| markers::finding_at(&markers, at));
        if let Some(finding) = pointed.and_then(|index| view.findings.get(index)) {
            let name = marker_name(finding, view.project, view.translator, view.lengths);
            Response::clone(&response).on_hover_text(name);
        }
        let nodes = Nodes {
            motion: self.motion(ui, camera),
            view,
            plan: &self.plan,
            markers: &markers,
            camera,
            selection,
        };
        match nodes.show(ui, &response) {
            Some(NodeAction::Focus(piece)) => {
                selection.focus(piece);
                response.request_focus();
            }
            Some(NodeAction::Choose(piece)) => selection.choose(piece),
            Some(NodeAction::Join(end)) => {
                if self.hand.is_some() {
                    self.hand_order = Some(HandOrder::Join(end));
                    ui.request_repaint();
                } else if self.measurement.is_some() {
                    self.measure_at(view, end);
                    ui.request_repaint();
                } else {
                    selection.add([end.piece]);
                }
            }
            Some(NodeAction::Open(finding)) => request = Some(PlanRequest::OpenFinding(finding)),
            None => {}
        }
        if self.camera != Some(camera) {
            self.camera = Some(camera);
            ui.request_repaint();
        }
        request
    }

    /// Whether the view, now at `camera`, moves or moved a moment ago.
    fn motion(&mut self, ui: &Ui, camera: Camera) -> Motion {
        let now = ui.input(|input| input.time);
        if self.camera.is_some_and(|last| last != camera) {
            self.moved_at = Some(now);
        }
        let left = self.moved_at.map(|moved| REST - (now - moved));
        if let Some(left) = left.filter(|left| *left > 0.0) {
            ui.request_repaint_after(Duration::try_from_secs_f64(left).unwrap_or_default());
            return Motion::Moving;
        }
        self.moved_at = None;
        Motion::Resting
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
        if let Some(place) = self.revealed.take()
            && !camera.seen(size).contains(place)
        {
            let wanted = Camera {
                centre: place,
                ..camera
            };
            self.glide = Some(Glide::new(ui, camera, wanted));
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

    fn paint(&self, ui: &Ui, view: PlanView<'_>, rect: Rect, camera: Camera) {
        let colour = |token: ColourToken| view.kit.colour(token).to_array();
        let ground = Ground {
            background: colour(ColourToken::CanvasBackground),
            minor_dots: colour(ColourToken::CanvasGridMinor),
            major_dots: colour(ColourToken::CanvasGridMajor),
        };
        let grid = match view.grid.dots {
            GridDots::Shown => {
                let spacing = view.project.settings().grid_spacing();
                Grid::new(spacing, camera.centre, camera.scale)
            }
            GridDots::Hidden => Grid::HIDDEN,
        };
        let view = View {
            rect,
            camera,
            pixels_per_point: ui.pixels_per_point(),
        };
        let painter = ui.painter_at(rect);
        painter.add(painting::ground(&self.key, ground, grid, view));
        for annotation in self.plan.annotations_in(camera.seen(rect.size())) {
            for (area, colour) in &annotation.areas {
                painter.add(area.shape(*colour, |point| camera.to_screen(point, rect)));
            }
        }
        painter.add(painting::track(&self.key, &self.plan, view));
    }
}
