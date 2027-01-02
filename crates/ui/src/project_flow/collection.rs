// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Saving the Collection and the question about its changes before the program ends (ADR-0023).

use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_collection::api::CollectionCommand;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use super::ProjectFlow;
use super::messages::Done;
use super::step::AddedVehicles;
use super::step::Answer;
use super::step::Step;
use crate::api::Ending;
use crate::collection_desk::CollectionRequest;
use crate::project_desk::Changes;
use crate::project_desk::ProjectRequest;
use crate::vehicle_import_dialog::VehicleImportDialog;
use crate::vehicle_preview::VehiclePreview;

impl ProjectFlow {
    /// Whether the Collection has changes that no file holds.
    pub(super) fn is_collection_unsaved(&mut self) -> bool {
        self.desk.state().collection.changes == Changes::Unsaved
    }

    pub(super) fn ask_collection(&mut self, request: CollectionRequest) {
        self.desk.ask(ProjectRequest::Collection(request));
    }

    /// Replaces the damaged file of the Collection, which takes the window until it is done.
    pub(crate) fn recover_collection(&mut self, context: &Context) {
        self.ask_collection(CollectionRequest::Recover);
        self.step = Step::Opening;
        context.request_repaint();
    }

    /// Asks what happens with the changes of the Collection that the end of the program would lose.
    pub(super) fn unsaved_collection_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        ending: Ending,
    ) -> Step {
        let title = translator.text(MessageId::new("project-unsaved-title"));
        let description = translator.text(MessageId::new("collection-unsaved"));
        let save = translator.text(MessageId::new("project-unsaved-save"));
        let discard = translator.text(MessageId::new("project-unsaved-discard"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let outcome = Dialog::new("unsaved-collection", &title, &cancel)
            .kind(DialogKind::Confirmation)
            .description(&description)
            .action(ActionKind::Default, &save, Answer::Save)
            .action(ActionKind::Destructive, &discard, Answer::Discard)
            .show(ui, kit, |_| ());
        match outcome {
            DialogOutcome::Open => Step::AskingCollection(ending),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(Answer::Discard) => self.quit(ui, ending),
            DialogOutcome::Chosen(Answer::Save) => {
                self.ask_collection(CollectionRequest::Save);
                Step::SavingCollection(ending)
            }
        }
    }

    /// Lets the user choose which vehicles of a file go into the Collection.
    pub(super) fn choose_vehicles(&mut self, preview: Arc<VehiclePreview>) -> Step {
        let collection = &self.desk.state().collection.collection;
        let dialog = VehicleImportDialog::new(preview, collection);
        Step::ChoosingVehicles(Box::new(dialog))
    }

    pub(super) fn vehicle_import_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        language: (&Translator, LengthUnit),
        mut dialog: Box<VehicleImportDialog>,
    ) -> Step {
        match dialog.show(ui, kit, language) {
            DialogOutcome::Open => Step::ChoosingVehicles(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(vehicles) => {
                let collection = &self.desk.state().collection.collection;
                let added = AddedVehicles {
                    count: vehicles.len(),
                    before: collection.vehicles().len(),
                };
                let command = CollectionCommand::AddVehicles(vehicles);
                self.ask_collection(CollectionRequest::Execute(command));
                ui.request_repaint();
                Step::AddingVehicles(added)
            }
        }
    }

    /// Tells the user that the vehicles are in the Collection, unless it did not take them.
    pub(super) fn vehicles_added(&mut self, context: &Context, added: AddedVehicles) -> Step {
        let collection = &self.desk.state().collection.collection;
        if collection.vehicles().len() > added.before {
            self.done.push(Done::Vehicles(added.count));
        }
        context.request_repaint();
        Step::Idle
    }
}
