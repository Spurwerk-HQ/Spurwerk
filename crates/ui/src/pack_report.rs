// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a pack holds and what is wrong with it, before it is installed (design system 13 §19).

use std::borrow::Cow;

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

use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::pack_desk::CheckedPack;
use crate::pack_desk::PackFinding;
use crate::pack_desk::PackKind;
use crate::pack_text;

const COLUMNS: [DialogColumn; 3] = [
    DialogColumn::text(MessageId::new("pack-finding-weight"), 0.9),
    DialogColumn::text(MessageId::new("pack-finding-place"), 1.2),
    DialogColumn::text(MessageId::new("pack-finding-text"), 2.1),
];

/// The report about one pack.
#[derive(Debug)]
pub(crate) struct PackReport {
    checked: CheckedPack,
    current: usize,
}

struct Rows<'a> {
    findings: &'a [PackFinding],
    current: usize,
    translator: &'a Translator,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.findings.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(finding) = self.findings.get(row) else {
            return Cow::default();
        };
        match column {
            0 => self.translator.text(pack_text::weight(finding)),
            1 => Cow::Owned(pack_text::place(finding, self.translator).unwrap_or_default()),
            _ => Cow::Owned(pack_text::finding(finding, self.translator)),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

impl PackReport {
    pub(crate) const fn new(checked: CheckedPack) -> Self {
        Self {
            checked,
            current: 0,
        }
    }

    /// Shows the report until the user installs the pack or goes back.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<()> {
        let title = translator.text(MessageId::new("pack-report-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let action = translator.text(match self.checked.replaces {
            Some(_) => MessageId::new("pack-replace"),
            None => MessageId::new("pack-install"),
        });
        let mut dialog = Dialog::new("pack-report", &title, &cancel).kind(DialogKind::List);
        if self.checked.pack.is_some() {
            dialog = dialog.action(ActionKind::Default, &action, ());
        }
        let summary = self.summary(translator);
        dialog.show(ui, kit, |ui| {
            Paragraph::new("summary", &summary).show(ui, kit);
            if self.checked.findings.is_empty() {
                let text = translator.text(MessageId::new("pack-without-findings"));
                Paragraph::new("fine", &text).show(ui, kit);
            } else {
                self.table(ui, kit, translator);
            }
        })
    }

    fn table(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator) {
        let findings = &self.checked.findings;
        let rows = Rows {
            findings,
            current: self.current,
            translator,
        };
        let table = DialogTable {
            id: "pack-findings",
            label: MessageId::new("pack-findings"),
            columns: &COLUMNS,
        };
        let request = table.show(ui, (kit, translator), &rows, self.current);
        if let Some(finding) = findings.get(self.current) {
            // The rows show the beginning of a long text only.
            let text = pack_text::finding(finding, translator);
            Paragraph::new("current", &text).show(ui, kit);
        }
        if let Some(RowRequest::Select(row) | RowRequest::Open(row)) = request {
            self.current = row;
        }
    }

    fn summary(&self, translator: &Translator) -> String {
        let CheckedPack { pack, replaces, .. } = &self.checked;
        let Some(pack) = pack else {
            let id = MessageId::new("pack-unusable");
            return translator.text(id).into_owned();
        };
        let arguments = Arguments::new()
            .text("name", pack.name(translator.tag()))
            .text("version", &pack.version);
        match (pack.kind, replaces) {
            (PackKind::Theme, None) => {
                translator.text_with(MessageId::new("pack-new-theme"), &arguments)
            }
            (PackKind::Language, None) => {
                translator.text_with(MessageId::new("pack-new-language"), &arguments)
            }
            (PackKind::Theme, Some(old)) => translator.text_with(
                MessageId::new("pack-other-theme-version"),
                &arguments.text("old", old),
            ),
            (PackKind::Language, Some(old)) => translator.text_with(
                MessageId::new("pack-other-language-version"),
                &arguments.text("old", old),
            ),
        }
    }
}
