// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs about files of other programs.

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::CatalogueCommand;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::LengthUnit;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::data_set_dialog::DataSetChoice;
use crate::data_set_dialog::DataSetDialog;
use crate::data_set_dialog::DataSets;
use crate::data_set_dialog::ImportOffer;
use crate::import_dialog::ImportDialog;
use crate::layout_dialog::LayoutChoice;
use crate::layout_dialog::LayoutDialog;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::project_flow::step::Goal;
use crate::project_flow::step::Step;

impl ProjectFlow {
    /// What the user wants with a file of another program, if this build can read one.
    pub(super) fn import_goal(&self) -> Option<Goal> {
        let importers = &self.components.importers;
        (!importers.is_empty()).then_some(Goal::Import)
    }

    pub(super) fn data_set_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: DataSetDialog,
    ) -> Step {
        let goal = self.import_goal();
        let state = self.desk.state();
        let sets = DataSets {
            catalogue: Arc::clone(&state.catalogue),
            history: state.catalogue_history,
            offer: match goal {
                Some(_) => ImportOffer::Offered,
                None => ImportOffer::Missing,
            },
        };
        let request = match dialog.show(ui, kit, translator, &sets) {
            DialogOutcome::Open => return Step::ShowingDataSets(dialog),
            DialogOutcome::Cancelled => return Step::Idle,
            DialogOutcome::Chosen(DataSetChoice::Import) => {
                ui.request_repaint();
                return goal.map_or(Step::Idle, |goal| self.choose(goal, translator));
            }
            DialogOutcome::Chosen(DataSetChoice::Remove(id)) => {
                ProjectRequest::ChangeCatalogue(CatalogueCommand::RemoveImport(id))
            }
            DialogOutcome::Chosen(DataSetChoice::Undo) => ProjectRequest::UndoCatalogue,
            DialogOutcome::Chosen(DataSetChoice::Redo) => ProjectRequest::RedoCatalogue,
        };
        self.desk.ask(request);
        ui.request_repaint();
        Step::ShowingDataSets(dialog)
    }

    /// Shows what a layout holds; the user decides whether it becomes a Project.
    pub(super) fn layout_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        language: (&Translator, LengthUnit),
        mut dialog: LayoutDialog,
    ) -> Step {
        match dialog.show(ui, kit, language) {
            DialogOutcome::Open => Step::PreviewingLayout(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(LayoutChoice::Vehicles(vehicles)) => {
                ui.request_repaint();
                self.choose_vehicles(vehicles)
            }
            DialogOutcome::Chosen(LayoutChoice::Open(preview, suggestions, vehicles)) => {
                self.desk
                    .ask(ProjectRequest::OpenLayout(preview, suggestions));
                ui.request_repaint();
                vehicles.map_or(Step::Opening, |vehicles| self.choose_vehicles(vehicles))
            }
        }
    }

    pub(super) fn import_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        language: (&Translator, LengthUnit),
        mut dialog: ImportDialog,
    ) -> Step {
        match dialog.show(ui, kit, language) {
            DialogOutcome::Open => Step::Importing(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(set) => {
                let import = CatalogueCommand::Import(set);
                self.desk.ask(ProjectRequest::ChangeCatalogue(import));
                ui.request_repaint();
                Step::Opening
            }
        }
    }
}
