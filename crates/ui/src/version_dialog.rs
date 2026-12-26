// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs about earlier versions of Projects and of the Collection (R-NF-7).

use std::borrow::Cow;
use std::time::SystemTime;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::collection_desk::CollectionRequest;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::project_desk::KeptVersion;
use crate::project_desk::ProjectRequest;
use crate::project_desk::VersionKey;
use crate::version_text;

const PROJECT: DialogColumn = DialogColumn::text(MessageId::new("versions-project"), 1.0);
const KEPT: DialogColumn = DialogColumn::text(MessageId::new("versions-kept"), 1.0);
const CHANGES: DialogColumn = DialogColumn::text(MessageId::new("versions-changes"), 1.0);

/// Whose versions a dialog is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VersionSubject {
    Projects,
    Collection,
}

impl VersionSubject {
    const fn columns(self) -> &'static [DialogColumn] {
        match self {
            Self::Projects => &[PROJECT, KEPT, CHANGES],
            Self::Collection => &[KEPT, CHANGES],
        }
    }

    /// Asks for `version` to be opened.
    pub(crate) const fn open(self, version: VersionKey) -> ProjectRequest {
        match self {
            Self::Projects => ProjectRequest::OpenVersion(version),
            Self::Collection => ProjectRequest::Collection(CollectionRequest::OpenVersion(version)),
        }
    }

    /// Notes that the unsaved changes of `version` are not wanted.
    pub(crate) const fn give_up(self, version: VersionKey) -> ProjectRequest {
        match self {
            Self::Projects => ProjectRequest::GiveUp(version),
            Self::Collection => ProjectRequest::Collection(CollectionRequest::GiveUp(version)),
        }
    }
}

/// What the user wants to do with changes that the program kept before it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Recovery {
    Open,
    GiveUp,
}

/// Offers the changes that `version` of `subject` holds.
pub(crate) fn offer(
    ui: &Ui,
    (kit, translator): (&Kit, &Translator),
    subject: VersionSubject,
    version: &KeptVersion,
) -> DialogOutcome<Recovery> {
    let text = |id| translator.text(id);
    let name = version_text::name(version, translator);
    let age = version_text::age(version, SystemTime::now(), translator);
    let arguments = Arguments::new().text("name", &name).text("age", &age);
    let title = text(MessageId::new("recovery-title"));
    let description = match subject {
        VersionSubject::Projects => MessageId::new("recovery-text"),
        VersionSubject::Collection => MessageId::new("collection-recovery"),
    };
    let description = translator.text_with(description, &arguments);
    let open = text(MessageId::new("recovery-open"));
    let give_up = text(MessageId::new("project-unsaved-discard"));
    let later = text(MessageId::new("recovery-later"));
    Dialog::new("recovery", &title, &later)
        .kind(DialogKind::Confirmation)
        .description(&description)
        .action(ActionKind::Default, &open, Recovery::Open)
        .action(ActionKind::Destructive, &give_up, Recovery::GiveUp)
        .show(ui, kit, |_| ())
}

/// The list of all versions, from which the user opens one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VersionDialog {
    subject: VersionSubject,
    /// The selected version; at first the newest one.
    selected: Option<VersionKey>,
}

struct Rows<'a> {
    subject: VersionSubject,
    versions: &'a [KeptVersion],
    selected: usize,
    translator: &'a Translator,
    now: SystemTime,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.versions.len()
    }

    fn id(&self, row: usize) -> u64 {
        // The place serves as the ID, because the rows are never sorted.
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(version) = self.versions.get(row) else {
            return Cow::Borrowed("");
        };
        let column = match self.subject {
            VersionSubject::Projects => column,
            // There is only one Collection, so nothing names it.
            VersionSubject::Collection => column + 1,
        };
        match column {
            0 => Cow::Owned(version_text::name(version, self.translator)),
            1 => Cow::Owned(version_text::age(version, self.now, self.translator)),
            _ if version.is_unsaved => self.translator.text(MessageId::new("versions-unsaved")),
            _ => Cow::Borrowed(""),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.selected
    }
}

impl VersionDialog {
    pub(crate) const fn of(subject: VersionSubject) -> Self {
        let selected = None;
        Self { subject, selected }
    }

    pub(crate) const fn subject(self) -> VersionSubject {
        self.subject
    }

    /// Shows the list; the outcome names the version to open.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        versions: &[KeptVersion],
    ) -> DialogOutcome<VersionKey> {
        let (title, hint, open) = match self.subject {
            VersionSubject::Projects => (
                MessageId::new("versions-title"),
                MessageId::new("versions-hint"),
                MessageId::new("versions-open"),
            ),
            VersionSubject::Collection => (
                MessageId::new("collection-versions-title"),
                MessageId::new("collection-versions-hint"),
                MessageId::new("recovery-open"),
            ),
        };
        let title = translator.text(title);
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let open = translator.text(open);
        let place = versions
            .iter()
            .position(|version| Some(version.key) == self.selected);
        let selected = place.unwrap_or_default();
        let mut dialog = Dialog::new("versions", &title, &cancel).kind(DialogKind::List);
        if let Some(version) = versions.get(selected) {
            dialog = dialog.action(ActionKind::Default, &open, version.key);
        }
        let mut opened = None;
        let outcome = dialog.show(ui, kit, |ui| {
            if versions.is_empty() {
                let empty = translator.text(MessageId::new("versions-empty"));
                Paragraph::new("empty", &empty).show(ui, kit);
                return;
            }
            let hint = translator.text(hint);
            Paragraph::new("hint", &hint).show(ui, kit);
            let rows = Rows {
                subject: self.subject,
                versions,
                selected,
                translator,
                now: SystemTime::now(),
            };
            let table = DialogTable {
                id: "versions",
                label: MessageId::new("versions-list"),
                columns: self.subject.columns(),
            };
            let key = |row: usize| versions.get(row).map(|version| version.key);
            match table.show(ui, (kit, translator), &rows, selected) {
                Some(RowRequest::Open(row)) => opened = key(row),
                Some(RowRequest::Select(row)) => self.selected = key(row),
                None => {}
            }
        });
        opened.map_or(outcome, DialogOutcome::Chosen)
    }
}
