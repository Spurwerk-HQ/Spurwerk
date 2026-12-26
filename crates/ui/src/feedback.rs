// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panel with everything that the detectors report (design system 15 §9).

mod entries;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::SearchField;
use spwk_ui_kit::api::SearchRequest;
use spwk_ui_kit::api::SortDirection;
use spwk_ui_kit::api::Sorting;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::feedback::entries::Entries;
use crate::operation_view::OperationView;

/// How the user looks at the feedback.
#[derive(Debug)]
pub(crate) struct Feedback {
    filter: String,
    column: usize,
    direction: SortDirection,
    /// The ID of the row that the user works with.
    current: Option<u64>,
    /// Whether the table gets the focus in the next frame.
    enters_table: bool,
}

impl Default for Feedback {
    fn default() -> Self {
        Self {
            filter: String::new(),
            column: 0,
            direction: SortDirection::Ascending,
            current: None,
            enters_table: false,
        }
    }
}

impl Feedback {
    /// Fills `ui` with the search field and the table.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        operation: OperationView<'_>,
    ) {
        let Some(station) = operation.snapshot.feedback_station() else {
            let text = translator.text(MessageId::new("feedback-no-station"));
            Paragraph::new("empty", &text).show(ui, kit);
            return;
        };
        let all = entries::of(station);
        let count = all.len();
        let sorted = entries::sorted(all, self.column, self.direction);
        let entries = Entries {
            translator,
            shown: entries::matching(sorted, &self.filter, translator),
            selected: self.current,
        };
        self.show_search(ui, kit, translator, (entries.count(), count));
        if entries.count() == 0 {
            let text = translator.text(MessageId::new("feedback-no-match"));
            Paragraph::new("no-match", &text).show(ui, kit);
            return;
        }
        self.show_table(ui, kit, &entries);
    }

    fn show_search(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        (shown, count): (usize, usize),
    ) {
        let whole = |value: usize| {
            #[expect(
                clippy::cast_precision_loss,
                reason = "there are a few thousand entries"
            )]
            let value = value as f64;
            Number { value, decimals: 0 }
        };
        let counts = Arguments::new()
            .number("shown", whole(shown))
            .number("count", whole(count));
        let results = translator.text_with(MessageId::new("feedback-results"), &counts);
        let name = translator.text(MessageId::new("feedback-search"));
        let clear = translator.text(MessageId::new("feedback-search-clear"));
        let field = SearchField::new("search", &name, &clear);
        match field.show(ui, kit, &self.filter, &results) {
            Some(SearchRequest::Filter(filter)) => self.filter = filter,
            Some(SearchRequest::EnterResults) => self.enters_table = true,
            None => {}
        }
    }

    fn show_table(&mut self, ui: &mut Ui, kit: &Kit, entries: &Entries<'_>) {
        let text = |id| entries.translator.text(id);
        let titles = [
            text(MessageId::new("feedback-source")),
            text(MessageId::new("feedback-state")),
        ];
        let columns = titles.each_ref().map(|title| Column {
            title,
            kind: ColumnKind::Text,
            share: 1.0,
        });
        let sorted = match self.direction {
            SortDirection::Ascending => MessageId::new("feedback-ascending"),
            SortDirection::Descending => MessageId::new("feedback-descending"),
        };
        let title = titles.get(self.column).map_or("", AsRef::as_ref);
        let title = Arguments::new().text("column", title);
        let sorting = Sorting {
            column: self.column,
            direction: self.direction,
            label: &entries.translator.text_with(sorted, &title),
        };
        let label = text(MessageId::new("panel-feedback"));
        let selected = text(MessageId::new("feedback-selected"));
        let mut table = Table::new("table", &label, &columns, &selected).sorting(sorting);
        if std::mem::take(&mut self.enters_table) {
            table = table.focused();
        }
        let shown = &entries.shown;
        let current = shown.iter().position(|one| Some(one.id()) == self.current);
        let id_of = |row: usize| shown.get(row).map(|entry| entry.id());
        match table.show(ui, kit, entries, current) {
            Some(
                TableRequest::Focus(row)
                | TableRequest::Choose(row)
                | TableRequest::Toggle(row)
                | TableRequest::Open(row)
                | TableRequest::Extend { focused: row, .. },
            ) => self.current = id_of(row),
            Some(TableRequest::Sort(column)) => self.sort(column),
            Some(_) | None => {}
        }
    }

    fn sort(&mut self, column: usize) {
        self.direction = match self.direction {
            SortDirection::Ascending if self.column == column => SortDirection::Descending,
            SortDirection::Ascending | SortDirection::Descending => SortDirection::Ascending,
        };
        self.column = column;
    }
}
