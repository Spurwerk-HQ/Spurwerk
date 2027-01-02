// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog for what the user says about a file of a note (ADR-0013 rule 9).

use eframe::egui::Ui;
use spwk_attachment::api::Attachment;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Marked;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Alternative;
use spwk_track::api::NoteFile;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::TextExtent;
use spwk_ui_kit::api::TextField;

use crate::attachment_dialog;

/// What the user has entered so far.
#[derive(Clone, Debug)]
pub(crate) struct AttachmentForm {
    pub(crate) note: ObjectId,
    /// The place of the file among those of the note.
    pub(crate) place: usize,
    title: String,
    /// The description of an image, which stays while the image is marked as decorative.
    description: String,
    is_decorative: Marked,
}

impl AttachmentForm {
    /// The form for the file at `place` of `note`, or `None` if there is none.
    pub(crate) fn new(project: &Project, note: ObjectId, place: usize) -> Option<Self> {
        let file = attachment_dialog::files_of(project, note).get(place)?;
        let (description, is_decorative) = match &file.alternative {
            Alternative::Missing => (String::new(), Marked::No),
            Alternative::Decorative => (String::new(), Marked::Yes),
            Alternative::Text(text) => (text.clone(), Marked::No),
        };
        Some(Self {
            note,
            place,
            title: file.title.clone(),
            description,
            is_decorative,
        })
    }

    /// Shows the dialog until the user decides; the outcome is the edit.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        (kit, translator): (&Kit, &Translator),
        project: &Project,
    ) -> DialogOutcome<Edit> {
        let text = |id| translator.text(id);
        let files = attachment_dialog::files_of(project, self.note);
        let attachment = files.get(self.place);
        let attachment = attachment.and_then(|file| project.attachment(file.content));
        let Some(attachment) = attachment else {
            return DialogOutcome::Cancelled;
        };
        let edit = self.edit(project, files);
        let title = text(MessageId::new("attachment-describe-title"));
        let cancel = text(MessageId::new("dialog-cancel"));
        let apply = text(MessageId::new("shape-apply"));
        let outcome = Dialog::new("attachment", &title, &cancel)
            .action(ActionKind::Default, &apply, ())
            .show(ui, kit, |ui| {
                self.fields(ui, (kit, translator), attachment);
                if edit.is_none() {
                    let long = text(MessageId::new("drawing-text-too-long"));
                    let long = Paragraph::new("too-long", &long);
                    long.kind(ParagraphKind::Error).show(ui, kit);
                }
            });
        match (outcome, edit) {
            (DialogOutcome::Chosen(()), Some(edit)) => DialogOutcome::Chosen(edit),
            (DialogOutcome::Cancelled, _) => DialogOutcome::Cancelled,
            (DialogOutcome::Open | DialogOutcome::Chosen(()), _) => DialogOutcome::Open,
        }
    }

    fn fields(
        &mut self,
        ui: &mut Ui,
        (kit, translator): (&Kit, &Translator),
        attachment: &Attachment,
    ) {
        let text = |id| translator.text(id);
        let label = text(MessageId::new("attachment-title"));
        if let Some(title) = TextField::new("title", &label).show(ui, kit, &self.title) {
            self.title = title;
        }
        if !attachment.media_type().is_image() {
            let own = text(MessageId::new("attachment-own-metadata"));
            Paragraph::new("metadata", &own).show(ui, kit);
            return;
        }
        let label = text(MessageId::new("attachment-decorative"));
        let hint = text(MessageId::new("attachment-decorative-hint"));
        let decorative = CheckBox::new("decorative", &label).hint(&hint);
        if let Some(marked) = decorative.show(ui, kit, self.is_decorative) {
            self.is_decorative = marked;
        }
        if self.is_decorative == Marked::No {
            let label = text(MessageId::new("attachment-description"));
            let field = TextField::new("description", &label).extent(TextExtent::Lines);
            if let Some(description) = field.show(ui, kit, &self.description) {
                self.description = description;
            }
        }
        let clean = text(MessageId::new("attachment-image-metadata"));
        Paragraph::new("metadata", &clean)
            .kind(ParagraphKind::Hint)
            .show(ui, kit);
    }

    /// The edit with what is entered, or `None` if a text is too long.
    fn edit(&self, project: &Project, files: &[NoteFile]) -> Option<Edit> {
        let mut files = files.to_vec();
        let file = files.get_mut(self.place)?;
        self.title.trim().clone_into(&mut file.title);
        let description = self.description.trim();
        file.alternative = match self.is_decorative {
            Marked::Yes => Alternative::Decorative,
            Marked::No if description.is_empty() => Alternative::Missing,
            Marked::No => Alternative::Text(description.to_owned()),
        };
        attachment_dialog::with_files(project, self.note, files)
    }
}
