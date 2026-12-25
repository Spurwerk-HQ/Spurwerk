// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Saving the Collection and the question about its changes before the program ends (ADR-0023).

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use super::ProjectFlow;
use super::step::Answer;
use super::step::Step;
use crate::collection_desk::CollectionRequest;
use crate::project_desk::Changes;
use crate::project_desk::ProjectRequest;

impl ProjectFlow {
    /// Whether the Collection has changes that no file holds.
    pub(super) fn is_collection_unsaved(&mut self) -> bool {
        self.desk.state().collection.changes == Changes::Unsaved
    }

    pub(super) fn ask_collection(&mut self, request: CollectionRequest) {
        self.desk.ask(ProjectRequest::Collection(request));
    }

    /// Asks what happens with the changes of the Collection that the end of the program would lose.
    pub(super) fn unsaved_collection_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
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
            DialogOutcome::Open => Step::AskingCollection,
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(Answer::Discard) => self.quit(ui),
            DialogOutcome::Chosen(Answer::Save) => {
                self.ask_collection(CollectionRequest::Save);
                Step::SavingCollection
            }
        }
    }
}
