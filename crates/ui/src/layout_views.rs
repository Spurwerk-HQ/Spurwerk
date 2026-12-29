// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the panels show of the layout.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::mem;
use std::sync::Arc;

use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::vec2;
use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Side;
use spwk_l10n::api::Translator;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::LengthToken;
use spwk_track::api::Journey;
use spwk_track::api::Object;
use spwk_track::api::TrackDistances;
use spwk_track::api::TrackPlan;
use spwk_ui_canvas::api::GridView;
use spwk_ui_canvas::api::PlanCanvas;
use spwk_ui_canvas::api::PlanPlace;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::Tool;
use spwk_ui_canvas::api::Wheel;
use spwk_ui_canvas::api::Zoom;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::catalogue_panel::CataloguePanel;
use crate::command::Command;
use crate::context_menu::PanelMenu;
use crate::docking::panel::Panel;
use crate::finding_list::FindingList;
use crate::inspector::Inspector;
use crate::known_heights::KnownHeights;
use crate::layer_panel::LayerPanel;
use crate::object_list::ObjectList;
use crate::overlay::Overlay;
use crate::part_list::PartList;
use crate::part_list::PartRequest;
use crate::parts_file::PartsFile;
use crate::project_desk::ProjectState;
use crate::situation::HandState;
use crate::situation::Situation;
use crate::situation::Surroundings;
use crate::vehicle_list::VehicleList;
use crate::view_request::ViewRequest;
use crate::way_between::WayBetween;
use crate::workspace::Workspace;

/// The views of the open Project, which share one selection.
#[derive(Debug, Default)]
pub(crate) struct LayoutViews {
    canvas: PlanCanvas,
    objects: ObjectList,
    findings: FindingList,
    layers: LayerPanel,
    catalogue: CataloguePanel,
    parts: PartList,
    parts_file: PartsFile,
    inspector: Inspector,
    vehicles: VehicleList,
    selection: Selection,
    way: WayBetween,
    heights: KnownHeights,
    grid: GridView,
    overlay: Option<Overlay>,
    /// The Project that the views were last shown for.
    opening: u64,
    /// Where the user left the other open Projects.
    left: BTreeMap<u64, LeftView>,
    requests: Vec<ViewRequest>,
    /// The last ID before pieces were asked for that are to be selected.
    awaited: Option<ObjectId>,
    /// Track that a dialog would lay.
    preview: Vec<Curve>,
    /// The context menu that is open.
    menu: Option<PanelMenu>,
}

/// What the user comes back to in a Project.
#[derive(Debug, Default)]
struct LeftView {
    place: PlanPlace,
    selection: Selection,
    layers: LayerPanel,
}

/// What the views are shown with.
#[derive(Clone, Copy)]
pub(crate) struct ViewContext<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) state: &'a ProjectState,
    pub(crate) wheel: Wheel,
    pub(crate) lengths: LengthUnit,
    /// The list that the user has opened from a file.
    pub(crate) listed: Option<&'a Arc<ListedParts>>,
    pub(crate) surroundings: Surroundings<'a>,
}

impl ViewContext<'_> {
    /// Reserves a header and three rows even when the controls above a table need to scroll.
    pub(crate) fn table_space<R>(self, ui: &mut Ui, fill: impl FnOnce(&mut Ui) -> R) -> R {
        const ROWS_WITH_HEADER: f32 = 4.0;
        let least = ROWS_WITH_HEADER * self.kit.length(LengthToken::SizeRowDense);
        let room = vec2(ui.available_width(), ui.available_height().max(least));
        ui.allocate_ui(room, fill).inner
    }
}

impl LayoutViews {
    pub(crate) const fn selection(&self) -> &Selection {
        &self.selection
    }

    /// What the commands depend on with these views of the Project.
    pub(crate) fn situation<'a>(
        &'a self,
        project: &'a ProjectState,
        surroundings: Surroundings<'a>,
    ) -> Situation<'a> {
        let Surroundings {
            shown,
            screen,
            clipboard,
            abilities,
        } = surroundings;
        Situation {
            shown,
            screen,
            project,
            selection: &self.selection,
            way: self.way(),
            tool: self.tool(),
            hand: self.hand(),
            clipboard,
            grid: self.grid,
            overlay: self.overlay,
            layer: self.layer_of_new_track(&project.project),
            abilities,
        }
    }

    /// Closes the context menu, because the user went on in another way.
    pub(crate) fn close_menu(&mut self, ui: &Ui) {
        if let Some(menu) = self.menu.take() {
            menu.place.close(ui);
        }
    }

    /// Follows the Project before any view is shown.
    pub(crate) fn follow(&mut self, state: &ProjectState) {
        if self.opening != state.opening {
            self.go_to(state);
        }
        let track = state.project.track();
        if self.awaited.is_some_and(|before| track.last_id() > before) {
            self.select_new(track);
        }
        self.selection.keep_known(state.project.track());
        self.way.follow(&state.project, &self.selection);
        self.heights.follow(&state.project);
        self.findings.follow(&state.findings);
        self.layers.follow(track);
    }

    /// Goes to another Project, to where the user left it.
    fn go_to(&mut self, state: &ProjectState) {
        let next = self.left.remove(&state.opening).unwrap_or_default();
        let before = mem::replace(&mut self.opening, state.opening);
        let left = LeftView {
            place: self.canvas.seen_place(),
            selection: mem::replace(&mut self.selection, next.selection),
            layers: mem::replace(&mut self.layers, next.layers),
        };
        self.left.insert(before, left);
        let is_open = |opening: &u64| state.open.iter().any(|open| open.opening == *opening);
        self.left.retain(|opening, _| is_open(opening));
        self.canvas.go_to(next.place);
        self.awaited = None;
    }

    /// Selects the objects that the next edit makes.
    pub(crate) fn await_new(&mut self, state: &ProjectState) {
        self.awaited = Some(state.project.track().last_id());
    }

    fn select_new(&mut self, track: &TrackPlan) {
        let Some(before) = self.awaited.take() else {
            return;
        };
        let objects = track.objects().map(Object::id);
        let new: BTreeSet<_> = objects.filter(|id| *id > before).collect();
        if let Some(last) = new.last().copied() {
            self.selection.replace(new, last);
        }
    }

    pub(crate) const fn tool(&self) -> Tool {
        self.canvas.tool()
    }

    pub(crate) fn set_tool(&mut self, tool: Tool) {
        self.canvas.set_tool(tool);
    }

    /// Selects those of `pieces` that the user can work with.
    pub(crate) fn select(&mut self, state: &ProjectState, pieces: &BTreeSet<ObjectId>) {
        self.selection.choose_open(state.project.track(), pieces);
    }

    /// The way between the two selected pieces.
    pub(crate) fn way(&self) -> Option<&Journey> {
        self.way.get()
    }

    pub(crate) const fn grid_mut(&mut self) -> &mut GridView {
        &mut self.grid
    }

    /// Shows `overlay` in place of any other, or puts it away.
    pub(crate) fn toggle_overlay(&mut self, overlay: Overlay) {
        self.overlay = (self.overlay != Some(overlay)).then_some(overlay);
    }

    pub(crate) const fn zoom(&mut self, zoom: Zoom) {
        self.canvas.zoom(zoom);
    }

    /// Shows track in the plan that a dialog would lay; returns whether it is other track than
    /// before.
    pub(crate) fn preview(&mut self, curves: &[Curve]) -> bool {
        let is_new = self.preview != curves;
        if is_new {
            self.preview = curves.to_vec();
        }
        is_new
    }

    /// Brings `place` into view.
    pub(crate) const fn reveal(&mut self, place: DVec2) {
        self.canvas.reveal(place);
    }

    /// The layer that takes new track, or `None` while none can.
    pub(crate) fn layer_of_new_track(&self, project: &Project) -> Option<ObjectId> {
        self.layers.of_new_track(project.track())
    }

    /// Fills `ui` with the content of `panel` and shows its context menu above it.
    pub(crate) fn show(&mut self, ui: &mut Ui, panel: Panel, context: ViewContext<'_>) {
        self.show_content(ui, panel, context);
        let Some(menu) = self.menu.filter(|menu| menu.panel == panel) else {
            return;
        };
        let situation = self.situation(context.state, context.surroundings);
        let after = menu.show(ui, context.kit, context.translator, situation);
        self.requests.extend(after.chosen.map(ViewRequest::Run));
        if !after.is_open {
            self.menu = None;
        }
    }

    fn show_content(&mut self, ui: &mut Ui, panel: Panel, context: ViewContext<'_>) {
        if panel == Panel::Objects {
            let list = ScrollArea::vertical()
                .show(ui, |ui| self.objects.show(ui, context, &mut self.selection));
            self.follow_request(list.inner, panel, context.state);
            return;
        }
        if panel == Panel::Findings {
            let request = self.findings.show(ui, context);
            self.follow_finding(request, context.state);
            return;
        }
        if panel == Panel::Layers {
            let edit = self.layers.show(ui, context);
            self.requests.extend(edit.map(ViewRequest::Edit));
            return;
        }
        if panel == Panel::Inspector {
            let edit = self.inspector.show(
                ui,
                context,
                &self.selection,
                self.way.get(),
                self.heights.get(),
            );
            self.requests.extend(edit.map(ViewRequest::Edit));
            return;
        }
        if panel == Panel::Catalogue {
            let layer = self.layer_of_new_track(&context.state.project);
            let catalogue =
                ScrollArea::vertical().show(ui, |ui| self.catalogue.show(ui, context, layer));
            self.follow_catalogue(catalogue.inner);
            return;
        }
        if panel == Panel::Parts {
            let request = self.parts.show(ui, context, &self.selection);
            self.requests.extend(request.map(|request| match request {
                PartRequest::Price(form) => ViewRequest::Price(form),
                PartRequest::ShowPlan => ViewRequest::Run(Command::Show(Workspace::Plan)),
            }));
            return;
        }
        if panel == Panel::PartsFile {
            let request = self.parts_file.show(ui, context);
            self.requests.extend(request.map(ViewRequest::PartsFile));
            return;
        }
        if panel == Panel::RollingStock {
            let request = self.vehicles.show(ui, context);
            self.requests.extend(request.map(ViewRequest::Vehicles));
            return;
        }
        if let Some(description) = description(panel) {
            ScrollArea::vertical().show(ui, |ui| {
                let text = context.translator.text(description);
                Paragraph::new("empty", &text).show(ui, context.kit);
            });
            return;
        }
        self.show_plan(ui, context);
    }

    /// Lets the user place a piece of `article`, whose track system has these `distances`.
    pub(crate) fn take(&mut self, article: Arc<Article>, distances: TrackDistances) {
        self.canvas.take(article, distances);
    }

    /// Whether the user is about to place a piece.
    pub(crate) fn hand(&self) -> HandState {
        if self.canvas.in_hand().is_some() {
            HandState::Holding
        } else {
            HandState::Empty
        }
    }

    /// Turns the piece that the user is about to place.
    pub(crate) fn turn_in_hand(&mut self, side: Side) {
        self.canvas.turn_in_hand(side);
    }

    /// What the user wants since the last call.
    pub(crate) fn take_requests(&mut self) -> Vec<ViewRequest> {
        mem::take(&mut self.requests)
    }
}

/// What belongs into a panel that has no content yet.
const fn description(panel: Panel) -> Option<MessageId> {
    let id = match panel {
        Panel::TrackPlan
        | Panel::Objects
        | Panel::Findings
        | Panel::Layers
        | Panel::Inspector
        | Panel::Catalogue
        | Panel::Parts
        | Panel::PartsFile
        | Panel::RollingStock => {
            return None;
        }
        Panel::ControlPanel => MessageId::new("panel-control-panel-description"),
        Panel::Throttles => MessageId::new("panel-throttles-description"),
        Panel::Documents => MessageId::new("panel-documents-description"),
        Panel::Decoders => MessageId::new("panel-decoders-description"),
    };
    Some(id)
}

#[cfg(test)]
impl LayoutViews {
    pub(crate) const fn overlay(&self) -> Option<Overlay> {
        self.overlay
    }
}

mod plan;
mod requests;
