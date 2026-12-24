// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs about what other programs bring into the Catalogue.

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::ImportedSet;
use spwk_l10n::api::Translator;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::data_set_dialog;
use crate::data_set_dialog::DataSetChoice;
use crate::data_set_dialog::DataSetDialog;
use crate::data_set_dialog::ImportOffer;
use crate::import_dialog::ImportDialog;
use crate::project_desk::ProjectRequest;
use crate::project_flow::Goal;
use crate::project_flow::ProjectFlow;
use crate::project_flow::Step;

impl ProjectFlow {
    /// What the user wants with a file of another program, if this build can read one.
    pub(super) fn import_goal(&self) -> Option<Goal> {
        self.importers.first().copied().map(Goal::Import)
    }

    pub(super) fn data_set_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: DataSetDialog,
    ) -> Step {
        let goal = self.import_goal();
        let offer = match goal {
            Some(_) => ImportOffer::Offered,
            None => ImportOffer::Missing,
        };
        let catalogue = Arc::clone(&self.desk.state().catalogue);
        match dialog.show(ui, kit, translator, (catalogue.imports(), offer)) {
            DialogOutcome::Open => Step::ShowingDataSets(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(choice) => {
                ui.request_repaint();
                match choice {
                    DataSetChoice::Remove(set) => Step::Removing(set),
                    DataSetChoice::Import => {
                        goal.map_or(Step::Idle, |goal| self.choose(goal, translator))
                    }
                }
            }
        }
    }

    pub(super) fn removal_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        set: Arc<ImportedSet>,
    ) -> Step {
        match data_set_dialog::confirm_removal(ui, kit, translator, &set) {
            DialogOutcome::Open => return Step::Removing(set),
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(()) => self.desk.ask(ProjectRequest::RemoveImport(set.id())),
        }
        ui.request_repaint();
        Step::ShowingDataSets(DataSetDialog::default())
    }

    pub(super) fn import_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: ImportDialog,
    ) -> Step {
        match dialog.show(ui, kit, translator) {
            DialogOutcome::Open => Step::Importing(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(set) => {
                self.desk.ask(ProjectRequest::Import(set));
                ui.request_repaint();
                Step::Opening
            }
        }
    }
}
