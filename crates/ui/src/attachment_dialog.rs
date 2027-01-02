// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of the files that belong to a note (R-TRK-12, design system 13 §15).

use std::borrow::Cow;

use eframe::egui::Ui;
use spwk_attachment::api::Attachment;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingShape;
use spwk_track::api::NoteFile;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::attachment_text;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectState;
use crate::size_text;

const COLUMNS: [DialogColumn; 4] = [
    DialogColumn::text(MessageId::new("attachment-title"), 1.3),
    DialogColumn::text(MessageId::new("attachment-kind"), 1.1),
    DialogColumn {
        title: MessageId::new("attachment-size"),
        kind: ColumnKind::Number,
        share: 0.9,
    },
    DialogColumn::text(MessageId::new("attachment-alternative"), 1.6),
];

/// Whether the files of a note can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AttachmentAccess {
    Editable,
    ReadOnly,
}

/// What can be done to the files of `note`.
pub(crate) fn access(state: &ProjectState, note: ObjectId) -> AttachmentAccess {
    let is_editable = state.project.track().is_editable(note);
    if state.access == ProjectAccess::Editable && is_editable {
        AttachmentAccess::Editable
    } else {
        AttachmentAccess::ReadOnly
    }
}

/// The files of `note`.
pub(crate) fn files_of(project: &Project, note: ObjectId) -> &[NoteFile] {
    let drawing = project.track().drawing(note);
    drawing.map_or(&[], |drawing| drawing.shape.files())
}

/// The edit that gives `note` these files instead of its own.
pub(crate) fn with_files(project: &Project, note: ObjectId, files: Vec<NoteFile>) -> Option<Edit> {
    let DrawingShape::Note(old) = &project.track().drawing(note)?.shape else {
        return None;
    };
    let mut new = old.clone();
    new.files = files;
    let shape = DrawingShape::Note(new);
    let object = note;
    shape.is_valid().then_some(Edit::Redraw { object, shape })
}

/// What the user wants to do with the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AttachmentChoice {
    Attach,
    /// Changes what is said about the file at this place.
    Describe(usize),
    Export(usize),
    Remove(usize),
}

/// The list of the files of one note.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AttachmentDialog {
    pub(crate) note: ObjectId,
    /// The current row.
    pub(crate) current: usize,
}

struct Rows<'a> {
    files: &'a [NoteFile],
    project: &'a Project,
    current: usize,
    translator: &'a Translator,
}

impl Rows<'_> {
    fn attachment(&self, row: usize) -> Option<&Attachment> {
        self.project.attachment(self.files.get(row)?.content)
    }
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.files.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let (Some(file), Some(attachment)) = (self.files.get(row), self.attachment(row)) else {
            return Cow::default();
        };
        match column {
            0 => attachment_text::title(file, self.translator),
            1 => attachment_text::kind(attachment.media_type(), self.translator),
            2 => {
                let bytes = u64::try_from(attachment.content().len()).unwrap_or(u64::MAX);
                Cow::Owned(size_text::size(bytes, self.translator))
            }
            _ if attachment.media_type().is_image() => {
                attachment_text::alternative(&file.alternative, self.translator)
            }
            _ => Cow::default(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

impl AttachmentDialog {
    pub(crate) const fn new(note: ObjectId) -> Self {
        Self { note, current: 0 }
    }

    /// Shows the list until the user decides.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        (kit, translator): (&Kit, &Translator),
        state: &ProjectState,
    ) -> DialogOutcome<AttachmentChoice> {
        let text = |id| translator.text(id);
        let files = files_of(&state.project, self.note);
        let access = access(state, self.note);
        self.current = self.current.min(files.len().saturating_sub(1));
        let title = text(MessageId::new("attachments-title"));
        let close = text(MessageId::new("dialog-close"));
        let labels = [
            text(MessageId::new("attachments-attach")),
            text(MessageId::new("attachments-describe")),
            text(MessageId::new("attachments-export")),
            text(MessageId::new("attachments-remove")),
        ];
        let [attach, describe, export, remove] = &labels;
        let mut dialog = Dialog::new("attachments", &title, &close).kind(DialogKind::List);
        if access == AttachmentAccess::Editable {
            dialog = dialog.action(ActionKind::Default, attach, AttachmentChoice::Attach);
        }
        if !files.is_empty() {
            let current = self.current;
            if access == AttachmentAccess::Editable {
                let choice = AttachmentChoice::Describe(current);
                dialog = dialog.action(ActionKind::Standard, describe, choice);
            }
            let choice = AttachmentChoice::Export(current);
            dialog = dialog.action(ActionKind::Standard, export, choice);
            if access == AttachmentAccess::Editable {
                let choice = AttachmentChoice::Remove(current);
                dialog = dialog.action(ActionKind::Destructive, remove, choice);
            }
        }
        let mut opened = None;
        let outcome = dialog.show(ui, kit, |ui| {
            if files.is_empty() {
                let empty = text(MessageId::new("attachments-empty"));
                Paragraph::new("empty", &empty).show(ui, kit);
                return;
            }
            let hint = text(MessageId::new("attachments-hint"));
            Paragraph::new("hint", &hint).show(ui, kit);
            let rows = Rows {
                files,
                project: &state.project,
                current: self.current,
                translator,
            };
            let table = DialogTable {
                id: "attachments",
                label: MessageId::new("attachments-title"),
                columns: &COLUMNS,
            };
            match table.show(ui, (kit, translator), &rows, self.current) {
                Some(RowRequest::Open(row)) if access == AttachmentAccess::Editable => {
                    opened = Some(AttachmentChoice::Describe(row));
                }
                Some(RowRequest::Select(row) | RowRequest::Open(row)) => self.current = row,
                None => {}
            }
        });
        opened.map_or(outcome, DialogOutcome::Chosen)
    }
}
