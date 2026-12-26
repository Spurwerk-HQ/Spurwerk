// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs about the files that belong to a note.

use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_attachment::api::Attachment;
use spwk_l10n::api::Translator;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::attachment_dialog;
use crate::attachment_dialog::AttachmentChoice;
use crate::attachment_dialog::AttachmentDialog;
use crate::attachment_form::AttachmentForm;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::project_flow::step::Goal;
use crate::project_flow::step::Step;

/// A file of a note that is to be written for other programs.
#[derive(Clone, Debug)]
pub(super) struct AttachmentCopy {
    /// The list to which the user returns.
    pub(super) list: AttachmentDialog,
    pub(super) title: String,
    pub(super) attachment: Attachment,
}

impl AttachmentCopy {
    /// The file at the current row of `list`.
    fn new(project: &Project, list: AttachmentDialog) -> Option<Self> {
        let file = attachment_dialog::files_of(project, list.note).get(list.current)?;
        Some(Self {
            list,
            title: file.title.clone(),
            attachment: project.attachment(file.content)?.clone(),
        })
    }
}

impl ProjectFlow {
    /// Shows the files that belong to `note`.
    pub(crate) fn show_attachments(&mut self, context: &Context, note: ObjectId) {
        self.step = Step::ShowingAttachments(AttachmentDialog::new(note));
        context.request_repaint();
    }

    /// Asks what the file is that `note` has just got.
    pub(super) fn describe_last(&mut self, note: ObjectId) {
        let project = &self.desk.state().project;
        let last = attachment_dialog::files_of(project, note).len();
        let form = last
            .checked_sub(1)
            .and_then(|last| AttachmentForm::new(project, note, last));
        if let Some(form) = form {
            self.step = Step::Describing(form);
        }
    }

    pub(super) fn attachment_dialog(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut dialog: AttachmentDialog,
    ) -> Step {
        let state = self.desk.state();
        let choice = match dialog.show(ui, (kit, translator), state) {
            DialogOutcome::Open => return Step::ShowingAttachments(dialog),
            DialogOutcome::Cancelled => return Step::Idle,
            DialogOutcome::Chosen(choice) => choice,
        };
        ui.request_repaint();
        let project = Arc::clone(&state.project);
        let note = dialog.note;
        let next = match choice {
            AttachmentChoice::Attach => Some(self.choose(Goal::Attach(note), translator)),
            AttachmentChoice::Describe(place) => {
                AttachmentForm::new(&project, note, place).map(Step::Describing)
            }
            AttachmentChoice::Export(current) => {
                let copy = AttachmentCopy::new(&project, AttachmentDialog { note, current });
                copy.map(|copy| self.choose(Goal::ExportAttachment(copy), translator))
            }
            AttachmentChoice::Remove(place) => {
                let mut files = attachment_dialog::files_of(&project, note).to_vec();
                if place < files.len() {
                    files.remove(place);
                }
                if let Some(edit) = attachment_dialog::with_files(&project, note, files) {
                    self.desk.ask(ProjectRequest::Edit(edit));
                }
                None
            }
        };
        next.unwrap_or(Step::ShowingAttachments(dialog))
    }

    pub(super) fn attachment_form(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        mut form: AttachmentForm,
    ) -> Step {
        let project = &self.desk.state().project;
        match form.show(ui, (kit, translator), project) {
            DialogOutcome::Open => return Step::Describing(form),
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(edit) => self.desk.ask(ProjectRequest::Edit(edit)),
        }
        ui.request_repaint();
        let (note, current) = (form.note, form.place);
        Step::ShowingAttachments(AttachmentDialog { note, current })
    }
}
