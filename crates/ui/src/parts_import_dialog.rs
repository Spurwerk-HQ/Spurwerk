// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a list of parts holds, before it is opened beside that of the plan (R-IO-7, R-IO-17,
//! design system 13 §18).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_list_import::api::KnownArticles;
use spwk_list_import::api::PartOutcome;
use spwk_list_import::api::PartProblem;
use spwk_list_import::api::PartRow;
use spwk_list_import::api::PartsImport;
use spwk_list_import::api::PartsReading;
use spwk_project::api::ListedParts;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::dialog_columns;
use crate::dialog_columns::DialogSide;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::list_columns;
use crate::list_columns::ListColumns;
use crate::list_desk::ListPreview;
use crate::list_desk::ListRequest;
use crate::project_desk::ProjectState;

const COLUMNS: [DialogColumn; 3] = [
    DialogColumn::text(MessageId::new("price-list-article"), 1.3),
    DialogColumn {
        title: MessageId::new("parts-quantity"),
        kind: ColumnKind::Number,
        share: 0.9,
    },
    DialogColumn::text(MessageId::new("import-result"), 1.6),
];

/// The dialog about one file.
#[derive(Debug)]
pub(crate) struct PartsImportDialog {
    preview: Arc<ListPreview>,
    columns: ListColumns,
    known: KnownArticles,
    reading: PartsReading,
    import: PartsImport,
    /// The current row.
    current: usize,
    /// How the file is to be read instead.
    wanted: Option<ListRequest>,
}

struct Rows<'a> {
    dialog: &'a PartsImportDialog,
    translator: &'a Translator,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.dialog.import.rows().len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(row) = self.dialog.import.rows().get(row) else {
            return Cow::default();
        };
        match column {
            0 => list_columns::article_name(&row.brand, &row.number).into(),
            1 => row.quantity.trim().into(),
            _ => outcome(row, self.translator).into(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.dialog.current
    }
}

impl PartsImportDialog {
    pub(crate) fn new(preview: Arc<ListPreview>, state: &ProjectState) -> Self {
        let reading = PartsReading::recognised(&preview.list);
        let mut dialog = Self {
            columns: ListColumns::of(&preview.list),
            known: KnownArticles::of(&state.catalogue, &state.project),
            reading,
            preview,
            import: PartsImport::default(),
            current: 0,
            wanted: None,
        };
        dialog.refresh();
        dialog
    }

    /// How the user wants the file to be read instead, each time only once.
    pub(crate) const fn take_wanted(&mut self) -> Option<ListRequest> {
        self.wanted.take()
    }

    fn refresh(&mut self) {
        self.import = PartsImport::new(&self.preview.list, &self.reading, &self.known);
        self.current = 0;
    }

    /// Shows the dialog until the user decides; the outcome is the list to open.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<ListedParts> {
        let title = translator.text(MessageId::new("parts-list-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let count = self.import.parts().len();
        let label = Arguments::new().number("count", Number::whole(count));
        let label = translator.text_with(MessageId::new("parts-list-action"), &label);
        let mut dialog = Dialog::new("parts-import", &title, &cancel).kind(DialogKind::Preview);
        if count > 0 && self.reading.is_complete() {
            dialog = dialog.action(ActionKind::Default, &label, ());
        }
        let before = self.reading.clone();
        let outcome = dialog.show(ui, kit, |ui| {
            dialog_columns::show(ui, kit, |ui, side| match side {
                DialogSide::Choices => self.choices(ui, (kit, translator)),
                DialogSide::Preview => self.rows(ui, (kit, translator)),
            });
        });
        if self.reading != before {
            self.refresh();
            ui.request_repaint();
        }
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            // What was entered last may change the list, so it is shown first.
            DialogOutcome::Chosen(()) if self.reading != before => DialogOutcome::Open,
            DialogOutcome::Chosen(()) => DialogOutcome::Chosen(ListedParts {
                file: self.preview.request.file.name(),
                parts: self.import.parts().to_vec(),
            }),
        }
    }

    fn choices(&mut self, ui: &mut Ui, look: (&Kit, &Translator)) {
        if let Some(separator) = self.columns.separator_field(ui, look) {
            self.wanted = Some(ListRequest {
                separator: Some(separator),
                ..self.preview.request.clone()
            });
        }
        self.columns.brand_fields(ui, look, &mut self.reading.brand);
        let label = MessageId::new("parts-number");
        if let Some(column) = self.columns.field(ui, look, label, self.reading.number) {
            self.reading.number = Some(column);
        }
        let label = MessageId::new("parts-quantity");
        if let Some(column) = self.columns.field(ui, look, label, self.reading.quantity) {
            self.reading.quantity = Some(column);
        }
        let texts = (
            MessageId::new("parts-list-name"),
            MessageId::new("parts-list-no-name"),
        );
        self.columns
            .optional_field(ui, look, texts, &mut self.reading.name);
    }

    fn rows(&mut self, ui: &mut Ui, (kit, translator): (&Kit, &Translator)) {
        for (place, paragraph) in self.summary(translator).iter().enumerate() {
            Paragraph::new(place, paragraph).show(ui, kit);
        }
        if !self.reading.is_complete() || self.import.rows().is_empty() {
            return;
        }
        let rows = Rows {
            dialog: self,
            translator,
        };
        let table = DialogTable {
            id: "parts-import",
            label: MessageId::new("import-list"),
            columns: &COLUMNS,
        };
        if let Some(RowRequest::Select(row) | RowRequest::Open(row)) =
            table.show(ui, (kit, translator), &rows, self.current)
        {
            self.current = row;
        }
    }

    /// The paragraphs above the table.
    fn summary(&self, translator: &Translator) -> Vec<String> {
        if !self.reading.is_complete() {
            let advice = MessageId::new("parts-list-incomplete");
            return vec![translator.text(advice).into_owned()];
        }
        let count = |fits: fn(PartOutcome) -> bool| {
            let rows = self.import.rows().iter();
            rows.filter(|row| fits(row.outcome)).count()
        };
        let counts = [
            (
                MessageId::new("parts-list-matched"),
                count(|one| one == PartOutcome::Known),
            ),
            (
                MessageId::new("parts-list-unmatched"),
                count(|one| one == PartOutcome::Unknown),
            ),
            (
                MessageId::new("parts-list-repeated"),
                count(|one| matches!(one, PartOutcome::Added(_))),
            ),
            (
                MessageId::new("price-list-unreadable"),
                count(|one| matches!(one, PartOutcome::Unreadable(_))),
            ),
        ];
        let nothing = self.import.parts().is_empty().then(|| {
            let nothing = MessageId::new("parts-list-nothing");
            translator.text(nothing).into_owned()
        });
        let counts = list_columns::counted_rows(counts, translator);
        nothing.into_iter().chain(counts).collect()
    }
}

/// Says what becomes of a row.
fn outcome(row: &PartRow, translator: &Translator) -> String {
    let (id, line) = match row.outcome {
        PartOutcome::Unreadable(problem) => {
            let id = match problem {
                PartProblem::Fields => MessageId::new("price-row-fields"),
                PartProblem::Brand => MessageId::new("price-row-brand"),
                PartProblem::Number => MessageId::new("price-row-number"),
                PartProblem::Quantity => MessageId::new("part-row-quantity"),
                PartProblem::Formula => MessageId::new("price-row-formula"),
                PartProblem::LongText => MessageId::new("price-row-long-text"),
            };
            (id, row.line)
        }
        PartOutcome::Added(line) => (MessageId::new("part-row-added"), line),
        PartOutcome::Unknown => (MessageId::new("part-row-unknown"), row.line),
        PartOutcome::Known => (MessageId::new("part-row-known"), row.line),
    };
    let line = Arguments::new().number("line", Number::whole(line));
    translator.text_with(id, &line)
}
