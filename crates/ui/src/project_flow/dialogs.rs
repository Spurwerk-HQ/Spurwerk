// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs over the window while the user works with files of Projects.

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::collection_desk::CollectionFault;
use crate::collection_desk::CollectionNotice;
use crate::collection_text;
use crate::export_dialog::ExportContext;
use crate::export_dialog::ExportDialog;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectNotice;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::project_flow::step::Answer;
use crate::project_flow::step::Goal;
use crate::project_flow::step::Next;
use crate::project_flow::step::Notice;
use crate::project_flow::step::Step;
use crate::project_list_dialog::ProjectListDialog;
use crate::project_text;
use crate::version_dialog;
use crate::version_dialog::Recovery;
use crate::version_dialog::VersionDialog;
use crate::version_dialog::VersionSubject;

/// What the user can do at once about a notice.
enum Remedy {
    /// Choosing a file.
    Choose(Goal),
    /// Replacing the damaged file of the Collection.
    RecoverCollection,
}

impl ProjectFlow {
    pub(super) fn export_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        (translator, lengths, languages): (&Translator, LengthUnit, &Languages),
        mut dialog: Box<ExportDialog>,
    ) -> Step {
        let project = Arc::clone(&self.desk.state().project);
        let catalogue = Arc::clone(&self.desk.state().catalogue);
        let prices = Arc::clone(&self.desk.state().prices);
        let context = ExportContext {
            kit,
            translator,
            lengths,
            project: &project,
            catalogue: &catalogue,
            prices: &prices,
            listed: self.listed.as_ref(),
            exporters: &self.components.exporters,
            today: (self.today)(),
            languages,
        };
        let outcome = dialog.show(ui, context);
        for image in dialog.take_wanted_images() {
            self.desk.ask(ProjectRequest::ReadImage(Box::new(image)));
        }
        match outcome {
            DialogOutcome::Open => Step::Exporting(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(export) => {
                ui.request_repaint();
                for edit in dialog.edits(&project) {
                    self.desk.ask(ProjectRequest::Edit(edit));
                }
                self.choose(Goal::Export(export), translator)
            }
        }
    }

    /// Asks what happens with the changes that `next` would lose.
    pub(super) fn unsaved_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        next: Next,
    ) -> Step {
        let title = translator.text(MessageId::new("project-unsaved-title"));
        let description = project_text::unsaved(self.desk.state(), translator);
        let save = translator.text(MessageId::new("project-unsaved-save"));
        let discard = translator.text(MessageId::new("project-unsaved-discard"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let outcome = Dialog::new("unsaved-project", &title, &cancel)
            .kind(DialogKind::Confirmation)
            .description(&description)
            .action(ActionKind::Default, &save, Answer::Save)
            .action(ActionKind::Destructive, &discard, Answer::Discard)
            .show(ui, kit, |_| ());
        match outcome {
            DialogOutcome::Open => Step::Asking(next),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(Answer::Discard) => self.discard(ui, next),
            DialogOutcome::Chosen(Answer::Save) => {
                if self.desk.state().file.is_some() {
                    self.desk.ask(ProjectRequest::Save);
                    Step::Saving(next)
                } else {
                    self.choose(Goal::Save(Some(next)), translator)
                }
            }
        }
    }

    pub(super) fn version_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: VersionDialog,
    ) -> Step {
        let subject = dialog.subject();
        let state = self.desk.state();
        let versions = match subject {
            VersionSubject::Projects => &state.versions,
            VersionSubject::Collection => &state.collection.versions,
        };
        match dialog.show(ui, kit, translator, versions) {
            DialogOutcome::Open => Step::Listing(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(version) => {
                ui.request_repaint();
                self.desk.ask(subject.open(version));
                Step::Opening
            }
        }
    }

    pub(super) fn project_list(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: ProjectListDialog,
    ) -> Step {
        match dialog.show(ui, kit, translator, self.desk.state()) {
            DialogOutcome::Open => Step::Switching(dialog),
            DialogOutcome::Cancelled => Step::Idle,
            DialogOutcome::Chosen(opening) => {
                ui.request_repaint();
                self.desk.ask(ProjectRequest::Show(opening));
                Step::Opening
            }
        }
    }

    /// Offers changes that the program kept before it ended; returns whether the offer still stands.
    fn recovery_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        (subject, version): (VersionSubject, &KeptVersion),
    ) -> bool {
        match version_dialog::offer(ui, (kit, translator), subject, version) {
            DialogOutcome::Open => return true,
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(Recovery::Open) => {
                self.desk.ask(subject.open(version.key));
                self.step = Step::Opening;
            }
            DialogOutcome::Chosen(Recovery::GiveUp) => {
                self.desk.ask(subject.give_up(version.key));
            }
        }
        ui.request_repaint();
        false
    }

    /// Tells the user what happened; returns the notice as long as its dialog is open.
    pub(super) fn notice_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        notice: Notice,
    ) -> Option<Notice> {
        let text = match &notice {
            Notice::Project(notice) => project_text::notice(notice, self.desk.state(), translator),
            Notice::Articles(obstacle, articles) => {
                let project = &self.desk.state().project;
                project_text::obstacle(*obstacle, articles, project, translator)
            }
            Notice::LeftUnsaved(subject, version) => {
                return self
                    .recovery_dialog(ui, kit, translator, (*subject, version))
                    .then_some(notice);
            }
        };
        let close = translator.text(MessageId::new("dialog-close"));
        let remedy = self.remedy(&notice);
        let label = remedy.as_ref().map(|(label, _)| translator.text(*label));
        let mut dialog = Dialog::new("project-notice", &text.title, &close);
        if let Some(label) = &label {
            dialog = dialog.action(ActionKind::Default, label, ());
        }
        let outcome = dialog.show(ui, kit, |ui| {
            for (index, paragraph) in text.paragraphs.iter().enumerate() {
                Paragraph::new(index, paragraph).show(ui, kit);
            }
        });
        match outcome {
            DialogOutcome::Open => Some(notice),
            DialogOutcome::Cancelled => None,
            DialogOutcome::Chosen(()) => {
                match remedy {
                    Some((_, Remedy::Choose(goal))) => self.step = self.choose(goal, translator),
                    Some((_, Remedy::RecoverCollection)) => self.recover_collection(ui),
                    None => {}
                }
                None
            }
        }
    }

    /// What the user can do at once about `notice`, with the label of its button.
    fn remedy(&mut self, notice: &Notice) -> Option<(MessageId, Remedy)> {
        let Notice::Project(notice) = notice else {
            return None;
        };
        match notice {
            ProjectNotice::OpenedReadOnly => {
                let is_copy_offered = self.desk.state().access.allows_copy();
                let save_copy = Remedy::Choose(Goal::Save(None));
                is_copy_offered.then_some((MessageId::new("project-save-copy"), save_copy))
            }
            ProjectNotice::MissingArticles(_) => {
                let goal = self.import_goal()?;
                Some((MessageId::new("data-sets-import"), Remedy::Choose(goal)))
            }
            ProjectNotice::Collection(
                CollectionNotice::ReadOnly(CollectionFault::Damaged)
                | CollectionNotice::NotRecovered(_),
            ) => {
                let versions = &self.desk.state().collection.versions;
                let label = collection_text::recover_label(versions);
                Some((label, Remedy::RecoverCollection))
            }
            ProjectNotice::NotOpened(..)
            | ProjectNotice::NotSaved(..)
            | ProjectNotice::NotExported(..)
            | ProjectNotice::NotKept(_)
            | ProjectNotice::NotImported(..)
            | ProjectNotice::NotAttached(..)
            | ProjectNotice::CatalogueNotSaved(_)
            | ProjectNotice::CatalogueUnread(_)
            | ProjectNotice::LayoutNotImported(..)
            | ProjectNotice::VehiclesNotImported(..)
            | ProjectNotice::ListNotImported(..)
            | ProjectNotice::PricesNotSaved(_)
            | ProjectNotice::PricesUnread
            | ProjectNotice::FilesLost
            | ProjectNotice::Collection(_) => None,
        }
    }
}
