// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panel with the messages on the connections (design system 15 §10, R-HW-20).

pub(crate) mod saving;

mod recorded;

use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::SearchField;
use spwk_ui_kit::api::SearchRequest;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;
use spwk_ui_kit::api::ToggleButton;

use crate::message_desk::MessageDesk;
use crate::message_desk::Watching;
use crate::operation_view::OperationView;
use crate::project_flow::ProjectFlow;
use crate::protocol_monitor::recorded::MessageColumn;
use crate::protocol_monitor::recorded::Recorded;
use crate::protocol_monitor::recorded::Rows;
use crate::protocol_monitor::recorded::whole;
use crate::protocol_monitor::saving::SaveOutcome;
use crate::protocol_monitor::saving::Saving;
use crate::record_store::RecordStore;

/// The height of the whole text of the chosen message, in rows of the table.
const TEXT_ROWS: f32 = 4.0;

/// The largest part of the space below the filter that the whole text takes.
const TEXT_SHARE: f32 = 0.4;

/// The least width of the messages in heights of a row.
const LEAST_TEXT_WIDTH: f32 = 4.0;

const COLUMNS: [MessageColumn; 3] = [
    MessageColumn::Time,
    MessageColumn::Direction,
    MessageColumn::Text,
];

const COLUMNS_OF_SEVERAL: [MessageColumn; 4] = [
    MessageColumn::Time,
    MessageColumn::Connection,
    MessageColumn::Direction,
    MessageColumn::Text,
];

/// Records the messages while its panel is in view.
#[derive(Debug)]
pub(crate) struct ProtocolMonitor {
    desk: Box<dyn MessageDesk>,
    saving: Saving,
    recorded: Recorded,
    filter: String,
    /// Whether the user wants the messages recorded.
    recording: Marked,
    /// Whether the panel was drawn in this frame.
    is_in_view: bool,
    /// The number of the entry that the keys work on.
    current: Option<u64>,
    /// The number of the entry that the user chose.
    selected: Option<u64>,
    /// Whether the table gets the focus in the next frame.
    enters_table: bool,
}

impl ProtocolMonitor {
    pub(crate) fn new(desk: Box<dyn MessageDesk>, store: Box<dyn RecordStore>) -> Self {
        Self {
            desk,
            saving: Saving::new(store),
            recorded: Recorded::default(),
            filter: String::new(),
            recording: Marked::Yes,
            is_in_view: false,
            current: None,
            selected: None,
            enters_table: false,
        }
    }

    /// Whether the user has to answer a dialog of the monitor first.
    pub(crate) const fn is_modal(&self) -> bool {
        self.saving.is_modal()
    }

    /// Takes what came in and leads through saving; call it in every frame after the panels.
    pub(crate) fn follow(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        project: &mut ProjectFlow,
    ) -> Option<SaveOutcome> {
        let is_watching = std::mem::take(&mut self.is_in_view) && self.recording == Marked::Yes;
        self.desk.watch(if is_watching {
            Watching::On
        } else {
            Watching::Off
        });
        self.recorded.add(self.desk.take(), translator);
        self.saving
            .show(ui, (kit, translator), &self.recorded, project)
    }

    /// Fills `ui` with the buttons, the filter and the messages.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        translator: &Translator,
        operation: OperationView<'_>,
    ) {
        self.is_in_view = true;
        for station in &operation.snapshot.connections {
            self.recorded.name(station.id, &station.name);
        }
        if operation.snapshot.connections.is_empty() && self.recorded.count() == 0 {
            let text = translator.text(MessageId::new("monitor-no-station"));
            Paragraph::new("empty", &text).show(ui, kit);
            return;
        }
        self.show_buttons(ui, kit, translator);
        self.show_search(ui, kit, translator);
        self.recorded.filter(&self.filter, translator);
        self.show_messages(ui, kit, translator);
    }

    fn show_buttons(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator) {
        let text = |id| translator.text(id);
        ui.horizontal_wrapped(|ui| {
            let label = text(MessageId::new("monitor-record"));
            if let Some(recording) =
                ToggleButton::new("record", &label).show(ui, kit, self.recording)
            {
                self.recording = recording;
            }
            // Holds for the buttons after it, which stay in this row, so that it can wrap.
            if self.recorded.count() == 0 {
                ui.disable();
            }
            let mut is_chosen = |key, label: &str| Button::new(key, label).show(ui, kit).clicked();
            if is_chosen("save", &text(MessageId::new("monitor-save"))) {
                self.saving.begin();
            }
            if is_chosen("clear", &text(MessageId::new("monitor-clear"))) {
                self.recorded.clear();
            }
        });
    }

    fn show_search(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator) {
        let rows = self.rows(translator, &COLUMNS);
        let count = |count: usize| whole(u64::try_from(count).unwrap_or(u64::MAX));
        let counts = Arguments::new()
            .number("shown", count(rows.count()))
            .number("count", count(self.recorded.count()));
        let results = translator.text_with(MessageId::new("monitor-results"), &counts);
        let name = translator.text(MessageId::new("monitor-search"));
        let clear = translator.text(MessageId::new("monitor-search-clear"));
        let field = SearchField::new("search", &name, &clear);
        match field.show(ui, kit, &self.filter, &results) {
            Some(SearchRequest::Filter(filter)) => self.filter = filter,
            Some(SearchRequest::EnterResults) => self.enters_table = true,
            None => {}
        }
    }

    fn show_messages(&mut self, ui: &mut Ui, kit: &Kit, translator: &Translator) {
        let columns: &[_] = if self.recorded.has_several_connections() {
            &COLUMNS_OF_SEVERAL
        } else {
            &COLUMNS
        };
        let enters_table = std::mem::take(&mut self.enters_table);
        let rows = self.rows(translator, columns);
        if rows.count() == 0 {
            let text = if self.recorded.count() > 0 {
                MessageId::new("monitor-no-match")
            } else if self.recording == Marked::Yes {
                MessageId::new("monitor-waiting")
            } else {
                MessageId::new("monitor-paused")
            };
            Paragraph::new("no-messages", &translator.text(text)).show(ui, kit);
            return;
        }
        // The current row keeps its entry, so that new messages do not move the view.
        let current = self.current.filter(|one| rows.row_of(*one).is_some());
        let current = current.or_else(|| rows.newest());
        let text = rows.selected_text();
        let space = ui.available_size();
        let text_height = if text.is_some() {
            let height = TEXT_ROWS * kit.length(LengthToken::SizeRowDense);
            height.min(TEXT_SHARE * space.y)
        } else {
            0.0
        };
        let table_size = vec2(space.x, space.y - text_height);
        let request = ui
            .allocate_ui(table_size, |ui| {
                let at = current.and_then(|one| rows.row_of(one));
                show_table(ui, kit, &rows, at, enters_table)
            })
            .inner;
        if let Some(text) = &text {
            ScrollArea::vertical()
                .id_salt("message")
                .auto_shrink(false)
                .show(ui, |ui| Paragraph::new("message", text).show(ui, kit));
        }
        let chosen = match request {
            Some(
                TableRequest::Focus(row)
                | TableRequest::Choose(row)
                | TableRequest::Toggle(row)
                | TableRequest::Open(row)
                | TableRequest::Extend { focused: row, .. },
            ) => rows.number(row),
            Some(_) | None => None,
        };
        self.current = chosen.or(current);
        self.selected = chosen.or(self.selected);
    }

    const fn rows<'a>(
        &'a self,
        translator: &'a Translator,
        columns: &'a [MessageColumn],
    ) -> Rows<'a> {
        Rows {
            recorded: &self.recorded,
            translator,
            columns,
            selected: self.selected,
        }
    }
}

fn show_table(
    ui: &mut Ui,
    kit: &Kit,
    rows: &Rows<'_>,
    current: Option<usize>,
    is_entered: bool,
) -> Option<TableRequest> {
    let titles: Vec<_> = rows
        .columns
        .iter()
        .map(|column| rows.translator.text(title(*column)))
        .collect();
    let unit = kit.length(LengthToken::SizeRowDense);
    let short: f32 = rows.columns.iter().copied().filter_map(short_width).sum();
    let rest = ui.available_width() - short * unit;
    let columns: Vec<_> = rows
        .columns
        .iter()
        .zip(&titles)
        .map(|(column, title)| Column {
            title,
            kind: match column {
                MessageColumn::Time => ColumnKind::Number,
                MessageColumn::Connection | MessageColumn::Direction | MessageColumn::Text => {
                    ColumnKind::Text
                }
            },
            share: match short_width(*column) {
                Some(width) => width * unit,
                None => rest.max(LEAST_TEXT_WIDTH * unit),
            },
        })
        .collect();
    let label = rows.translator.text(MessageId::new("panel-monitor"));
    let selected = rows.translator.text(MessageId::new("monitor-selected"));
    let mut table = Table::new("table", &label, &columns, &selected);
    if is_entered {
        table = table.focused();
    }
    table.show_single(ui, kit, rows, current, |key| rows.row_of(key))
}

/// The width of a column with short texts, in heights of a row; the messages take the rest.
const fn short_width(column: MessageColumn) -> Option<f32> {
    match column {
        MessageColumn::Time => Some(3.0),
        MessageColumn::Direction => Some(3.5),
        MessageColumn::Connection => Some(4.0),
        MessageColumn::Text => None,
    }
}

const fn title(column: MessageColumn) -> MessageId {
    match column {
        MessageColumn::Time => MessageId::new("monitor-time"),
        MessageColumn::Connection => MessageId::new("monitor-connection"),
        MessageColumn::Direction => MessageId::new("monitor-direction"),
        MessageColumn::Text => MessageId::new("monitor-message"),
    }
}
