// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panels of the workspace that is shown.

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_collection::api::CollectionCommand;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Tabs;
use spwk_ui_kit::api::WorkspaceIcon;

use super::OpenDialog;
use super::Workbench;
use super::commands::surroundings;
use crate::article_dialog::ArticleDialog;
use crate::collection_desk::CollectionRequest;
use crate::docking::docks::DockContext;
use crate::docking::docks::DockEvents;
use crate::docking::docks::DockKeys;
use crate::docking::docks::Docks;
use crate::docking::focus_cycle::Stop;
use crate::docking::monitor::Monitor;
use crate::docking::panel::Panel;
use crate::drawing_dialog::DrawingDialog;
use crate::drawing_dialog::DrawingUse;
use crate::floating_notice::NoticeState;
use crate::layout_views::ViewContext;
use crate::parts_file::PartsFileRequest;
use crate::preferences::FloatingNotice;
use crate::project_desk::ProjectRequest;
use crate::project_flow::FileCommand;
use crate::vehicle_list::VehicleRequest;
use crate::view_request::ViewRequest;
use crate::workspace::Workspace;

fn workspace_icon(task: Workspace) -> WorkspaceIcon {
    match task {
        Workspace::Plan => WorkspaceIcon::Measure,
        Workspace::Simulate => WorkspaceIcon::Record,
        Workspace::Build => WorkspaceIcon::Layers,
        Workspace::Manage => WorkspaceIcon::Grid,
        Workspace::Operate => WorkspaceIcon::Settings,
    }
}

impl Workbench {
    /// Shows the workspace tabs and returns events from their panels and floating windows.
    pub(super) fn workspace_tabs(
        &mut self,
        ui: &mut Ui,
        monitors: &dyn Fn() -> Vec<Monitor>,
    ) -> DockEvents {
        self.arrange_shown();

        let translator = &self.translator;
        let names: Vec<_> = self
            .workspaces
            .iter()
            .map(|workspace| translator.text(workspace.descriptor().name))
            .collect();
        let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
        let shown = self.workspaces.iter().position(|one| *one == self.shown);
        let icons: Vec<_> = self
            .workspaces
            .iter()
            .copied()
            .map(workspace_icon)
            .collect();
        let label = translator.text(MessageId::new("workspaces"));
        let is_modal = self.has_dialog();
        let has_band = self.floating_notice != NoticeState::Closed;
        let stops = has_band.then_some(Stop::NoticeBand).into_iter();
        let has_toast = !self.toasts.is_empty();
        let stops: Vec<_> = stops.chain(has_toast.then_some(Stop::Toast)).collect();
        let context = DockContext {
            kit: &self.kit,
            translator,
            keys: if is_modal {
                DockKeys::Held
            } else if self.platform_menus.is_some() {
                DockKeys::Platform
            } else {
                DockKeys::Commands(&self.key_map)
            },
            stops: &stops,
            monitors,
        };
        let listed = self.project.listed().map(Arc::clone);
        let surroundings = surroundings(ui, self.shown, &self.clipboard, &self.project);
        let view = ViewContext {
            kit: &self.kit,
            translator,
            state: self.project.state(),
            wheel: self.preferences.wheel,
            lengths: self.preferences.lengths,
            listed: listed.as_ref(),
            surroundings,
        };
        let (docks, views) = (&mut self.docks, &mut self.views);
        let mut events = DockEvents::default();
        let chosen = Tabs::new("workspaces", &label, &names)
            .workspace(&icons, &self.title)
            .show(ui, &self.kit, shown.unwrap_or_default(), |ui, _| {
                events = docks.show(ui, context, &mut |ui, panel| views.show(ui, panel, view));
            });
        if let Some(workspace) = chosen.and_then(|index| self.workspaces.get(index)) {
            self.shown = *workspace;
        }
        self.types_beside = events.is_typing;
        self.follow_docks(ui, events);
        self.follow_views(ui, monitors);
        events
    }

    /// Brings the panels of the shown workspace.
    fn arrange_shown(&mut self) {
        if self.docks.workspace() != self.shown {
            let arranged = self.preferences.arrangements.get(&self.shown);
            self.docks = Docks::new(self.shown, arranged);
        }
    }

    /// Goes to a list of parts that the user has just opened.
    pub(super) fn follow_new_list(&mut self, ui: &Ui) {
        if self.project.take_new_list() && self.workspaces.contains(&Workspace::Build) {
            self.shown = Workspace::Build;
            self.arrange_shown();
            self.docks.enter(ui, Panel::PartsFile);
        }
    }

    fn follow_docks(&mut self, ui: &Ui, events: DockEvents) {
        if events.is_changed {
            let arrangement = self.docks.arrangement().clone();
            let arrangements = &mut self.preferences.arrangements;
            arrangements.insert(self.docks.workspace(), arrangement);
            self.note_change(ui);
        }
        if events.has_floated
            && self.preferences.floating_notice == FloatingNotice::Wanted
            && spwk_ui_kit::api::has_assistive_technology(ui)
        {
            self.floating_notice = NoticeState::Open;
            ui.request_repaint();
        }
        match events.entered {
            Some(Stop::NoticeBand) => self.floating_notice = NoticeState::Awaited,
            Some(Stop::Toast) => self.toasts.enter(),
            Some(Stop::Panel(_)) | None => return,
        }
        ui.request_repaint();
    }

    /// Does what the user wants in the views of the Project.
    fn follow_views(&mut self, ui: &Ui, monitors: &dyn Fn() -> Vec<Monitor>) {
        for request in self.views.take_requests() {
            match request {
                ViewRequest::Edit(edit) => self.project.ask(ui, ProjectRequest::Edit(edit)),
                ViewRequest::Run(command) => self.run(ui, command, monitors),
                ViewRequest::Enter(panel) => self.docks.enter(ui, panel),
                ViewRequest::Place(article) => {
                    self.docks.enter(ui, Panel::TrackPlan);
                    let state = self.project.state();
                    let distances = state.project.distances_like(&article, &state.catalogue);
                    self.views.take(article, distances);
                }
                ViewRequest::Annotate(figure, place) => {
                    let project = &self.project.state().project;
                    let layer = self.views.layer_of_new_track(project);
                    let shape = figure.shape(place, place);
                    let dialog =
                        layer.map(|layer| DrawingDialog::new(DrawingUse::Placed(layer), shape));
                    self.dialog = dialog.map(OpenDialog::Drawing);
                }
                ViewRequest::Describe(article) => {
                    self.dialog = Some(OpenDialog::Article(ArticleDialog::new(article)));
                }
                ViewRequest::FitIn(article, placement, line) => {
                    self.fit_in(ui, &article, placement, line);
                }
                ViewRequest::Cut(dialog) => self.dialog = Some(OpenDialog::Cut(dialog)),
                ViewRequest::Price(form) => self.project.edit_price(ui, form),
                ViewRequest::PartsFile(PartsFileRequest::Import) => {
                    let command = FileCommand::ImportParts;
                    self.project.run(ui, command, &self.translator);
                }
                ViewRequest::PartsFile(PartsFileRequest::Close) => self.project.close_list(),
                ViewRequest::Vehicles(VehicleRequest::Describe(form)) => {
                    self.dialog = Some(OpenDialog::Vehicle(form));
                }
                ViewRequest::Vehicles(VehicleRequest::Import) => {
                    let command = FileCommand::ImportVehicles;
                    self.project.run(ui, command, &self.translator);
                }
                ViewRequest::Vehicles(VehicleRequest::Remove(vehicles)) => {
                    let edit = CollectionCommand::RemoveVehicles(vehicles);
                    let request = CollectionRequest::Execute(edit);
                    self.project.ask(ui, ProjectRequest::Collection(request));
                }
                ViewRequest::Vehicles(VehicleRequest::Recover) => {
                    self.project.recover_collection(ui);
                }
                ViewRequest::ShowDataSets => {
                    let command = FileCommand::DataSets;
                    self.project.run(ui, command, &self.translator);
                }
            }
        }
    }
}
