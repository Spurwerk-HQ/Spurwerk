// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs about earlier versions of Projects (R-NF-7).

use std::borrow::Cow;
use std::time::SystemTime;

use eframe::egui::Ui;
use eframe::egui::Vec2;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::project_desk::KeptVersion;
use crate::project_desk::VersionKey;
use crate::version_text;

/// How many rows the list shows without scrolling, its header included.
const ROWS_IN_VIEW: u8 = 9;

/// What the user wants to do with changes that the program kept before it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Recovery {
    Open,
    GiveUp,
}

/// Offers the changes that `version` holds.
pub(crate) fn offer(
    ui: &Ui,
    kit: &Kit,
    translator: &Translator,
    version: &KeptVersion,
) -> DialogOutcome<Recovery> {
    let text = |id| translator.text(id);
    let name = version_text::name(version, translator);
    let age = version_text::age(version, SystemTime::now(), translator);
    let arguments = Arguments::new().text("name", &name).text("age", &age);
    let title = text(MessageId::new("recovery-title"));
    let description = translator.text_with(MessageId::new("recovery-text"), &arguments);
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct VersionDialog {
    /// The selected version; at first the newest one.
    selected: Option<VersionKey>,
}

struct Rows<'a> {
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
    /// Shows the list; the outcome names the version to open.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        versions: &[KeptVersion],
    ) -> DialogOutcome<VersionKey> {
        let title = translator.text(MessageId::new("versions-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let open = translator.text(MessageId::new("versions-open"));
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
            let hint = translator.text(MessageId::new("versions-hint"));
            Paragraph::new("hint", &hint).show(ui, kit);
            let rows = Rows {
                versions,
                selected,
                translator,
                now: SystemTime::now(),
            };
            match table(ui, kit, &rows) {
                Some(TableRequest::Open(row)) => {
                    opened = versions.get(row).map(|version| version.key);
                }
                Some(
                    TableRequest::Focus(row)
                    | TableRequest::Choose(row)
                    | TableRequest::Toggle(row)
                    | TableRequest::Extend { focused: row, .. },
                ) => self.selected = versions.get(row).map(|version| version.key),
                Some(TableRequest::Remove | TableRequest::Sort(_) | _) | None => {}
            }
        });
        opened.map_or(outcome, DialogOutcome::Chosen)
    }
}

fn table(ui: &mut Ui, kit: &Kit, rows: &Rows<'_>) -> Option<TableRequest> {
    let translator = rows.translator;
    let label = translator.text(MessageId::new("versions-list"));
    let selected = translator.text(MessageId::new("piece-selected"));
    let titles = [
        MessageId::new("versions-project"),
        MessageId::new("versions-kept"),
        MessageId::new("versions-changes"),
    ]
    .map(|title| translator.text(title));
    let columns = titles.each_ref().map(|title| Column {
        title,
        kind: ColumnKind::Text,
        share: 1.0,
    });
    let lines = u8::try_from(rows.count()).unwrap_or(u8::MAX);
    let lines = lines.saturating_add(1).min(ROWS_IN_VIEW);
    let height = kit.length(LengthToken::SizeRowDense) * f32::from(lines);
    let size = Vec2::new(ui.available_width(), height);
    ui.allocate_ui(size, |ui| {
        ui.set_max_height(height);
        Table::new("versions", &label, &columns, &selected).show(ui, kit, rows, Some(rows.selected))
    })
    .inner
}
