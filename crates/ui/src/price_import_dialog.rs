// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the import of a price list would change, before it changes anything (R-IO-7, R-IO-17,
//! design system 13 §17).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_list_import::api::Brand;
use spwk_list_import::api::KnownArticles;
use spwk_list_import::api::PriceImport;
use spwk_list_import::api::PriceOutcome;
use spwk_list_import::api::PriceReading;
use spwk_list_import::api::UnknownArticles;
use spwk_ports_platform::api::Marked;
use spwk_prices::api::Currency;
use spwk_prices::api::DecimalSign;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceList;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;
use spwk_ui_kit::api::TextField;

use crate::choice::Choice;
use crate::dialog_columns;
use crate::dialog_columns::DialogSide;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;
use crate::list_columns::ListColumns;
use crate::list_desk::ListPreview;
use crate::list_desk::ListRequest;
use crate::price_form;
use crate::price_text;
use crate::project_desk::ProjectState;

const COLUMNS: [DialogColumn; 3] = [
    DialogColumn::text(MessageId::new("price-list-article"), 1.3),
    DialogColumn {
        title: MessageId::new("parts-price"),
        kind: ColumnKind::Number,
        share: 0.9,
    },
    DialogColumn::text(MessageId::new("import-result"), 1.6),
];

/// The dialog about one file.
#[derive(Debug)]
pub(crate) struct PriceImportDialog {
    preview: Arc<ListPreview>,
    columns: ListColumns,
    known: KnownArticles,
    prices: Arc<PriceList>,
    reading: PriceReading,
    /// The currency as the user writes it.
    currency: String,
    import: PriceImport,
    /// The current row.
    current: usize,
    /// How the file is to be read instead.
    wanted: Option<ListRequest>,
}

struct Rows<'a> {
    dialog: &'a PriceImportDialog,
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
        match (column, &row.price) {
            (0, _) => [&*row.brand, &*row.number]
                .join(" ")
                .trim()
                .to_owned()
                .into(),
            (1, Ok(price)) => price_text::price(*price, self.translator).into(),
            (1, Err(text)) => text.into(),
            _ => price_text::outcome(row, self.translator).into(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.dialog.current
    }
}

impl PriceImportDialog {
    pub(crate) fn new(preview: Arc<ListPreview>, state: &ProjectState) -> Self {
        let reading = PriceReading::recognised(&preview.list);
        let mut dialog = Self {
            columns: ListColumns::of(&preview.list),
            known: KnownArticles::of(&state.catalogue, &state.project),
            prices: Arc::clone(&state.prices),
            currency: currency_text(reading.currency),
            reading,
            preview,
            import: PriceImport::default(),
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
        let (list, reading) = (&self.preview.list, &self.reading);
        self.import = PriceImport::new(list, reading, &self.known, &self.prices);
        self.current = 0;
    }

    /// Shows the dialog until the user decides; the outcome is the change of the prices.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<PriceCommand> {
        let title = translator.text(MessageId::new("price-list-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let count = self.import.command().keep.len();
        let label = Arguments::new().number("count", Number::whole(count));
        let label = translator.text_with(MessageId::new("price-list-action"), &label);
        let mut dialog = Dialog::new("price-import", &title, &cancel).kind(DialogKind::Preview);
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
            // What was entered last may change what is taken over, so it is shown first.
            DialogOutcome::Chosen(()) if self.reading != before => DialogOutcome::Open,
            DialogOutcome::Chosen(()) => DialogOutcome::Chosen(self.import.command().clone()),
        }
    }

    fn choices(&mut self, ui: &mut Ui, look: (&Kit, &Translator)) {
        let (kit, translator) = look;
        if let Some(separator) = self.columns.separator_field(ui, look) {
            self.wanted = Some(ListRequest {
                separator: Some(separator),
                ..self.preview.request.clone()
            });
        }
        self.brand_fields(ui, look);
        let label = MessageId::new("parts-number");
        if let Some(column) = self.columns.field(ui, look, label, self.reading.number) {
            self.reading.number = Some(column);
        }
        let label = MessageId::new("price-list-price");
        if let Some(column) = self.columns.field(ui, look, label, self.reading.price) {
            self.reading.price = Some(column);
            let stated = self.reading.currency;
            self.reading.recognise_prices(&self.preview.list);
            self.reading.currency = self.reading.currency.or(stated);
            self.currency = currency_text(self.reading.currency);
        }
        let signs = DecimalSign::ALL.map(|sign| {
            let name = match sign {
                DecimalSign::Point => MessageId::new("price-list-point"),
                DecimalSign::Comma => MessageId::new("price-list-comma"),
            };
            (translator.text(name).into_owned(), sign)
        });
        let field = Choice::new(MessageId::new("price-list-decimal-sign"));
        if let Some(sign) = field.show(ui, look, signs, self.reading.decimal_sign) {
            self.reading.decimal_sign = sign;
        }
        if let Some(currency) = price_form::currency_field(ui, look, &self.currency) {
            self.reading.currency = currency.parse().ok();
            self.currency = currency;
        }
        let label = translator.text(MessageId::new("price-list-unknown"));
        let hint = translator.text(MessageId::new("price-list-unknown-hint"));
        let marked = match self.reading.unknown {
            UnknownArticles::LeftOut => Marked::No,
            UnknownArticles::Kept => Marked::Yes,
        };
        let unknown = CheckBox::new("unknown", &label).hint(&hint);
        if let Some(marked) = unknown.show(ui, kit, marked) {
            self.reading.unknown = match marked {
                Marked::No => UnknownArticles::LeftOut,
                Marked::Yes => UnknownArticles::Kept,
            };
        }
    }

    /// The column with the brands, or the brand of all articles.
    fn brand_fields(&mut self, ui: &mut Ui, look: (&Kit, &Translator)) {
        let (kit, translator) = look;
        if let Some(brand) = self.columns.brand_field(ui, look, &self.reading.brand) {
            self.reading.brand = brand;
        }
        if let Brand::Same(brand) = &mut self.reading.brand {
            let label = translator.text(MessageId::new("list-brand-name"));
            if let Some(name) = TextField::new("brand-name", &label).show(ui, kit, brand) {
                *brand = name;
            }
        }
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
            id: "price-import",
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
            let advice = MessageId::new("price-list-incomplete");
            return vec![translator.text(advice).into_owned()];
        }
        let count = |fits: fn(PriceOutcome) -> bool| {
            let rows = self.import.rows().iter();
            rows.filter(|row| fits(row.outcome)).count()
        };
        let is_unknown = |one| matches!(one, PriceOutcome::Unknown | PriceOutcome::UnknownKept);
        let counts = [
            (
                MessageId::new("price-list-taken"),
                count(PriceOutcome::is_taken),
            ),
            (
                MessageId::new("price-list-replaced"),
                count(|one| matches!(one, PriceOutcome::Replaces(_))),
            ),
            (MessageId::new("price-list-unmatched"), count(is_unknown)),
            (
                MessageId::new("price-list-unreadable"),
                count(|one| matches!(one, PriceOutcome::Unreadable(_))),
            ),
        ];
        let nothing = MessageId::new("price-list-nothing");
        let is_nothing = self.import.command().keep.is_empty();
        let nothing = is_nothing.then(|| translator.text(nothing).into_owned());
        let counts = counts.into_iter().filter(|(_, count)| *count > 0);
        let counts = counts.map(|(id, count)| {
            let count = Arguments::new().number("count", Number::whole(count));
            translator.text_with(id, &count)
        });
        nothing.into_iter().chain(counts).collect()
    }
}

fn currency_text(currency: Option<Currency>) -> String {
    currency.map_or_else(String::new, |currency| currency.to_string())
}
