// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A table in a dialog, only as high as its rows need.

use eframe::egui::Ui;
use eframe::egui::Vec2;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

/// How many rows are in view without scrolling, the header included.
const ROWS_IN_VIEW: u8 = 9;

/// A column of the table.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DialogColumn {
    pub(crate) title: MessageId,
    pub(crate) kind: ColumnKind,
    /// The width compared with the other columns.
    pub(crate) share: f32,
}

impl DialogColumn {
    pub(crate) const fn text(title: MessageId, share: f32) -> Self {
        let kind = ColumnKind::Text;
        Self { title, kind, share }
    }
}

/// What the user does with a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowRequest {
    /// Makes it the current one.
    Select(usize),
    /// Takes it at once.
    Open(usize),
}

/// A table of which one row is the current one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DialogTable<'a> {
    pub(crate) id: &'static str,
    /// The name for assistive technology.
    pub(crate) label: MessageId,
    pub(crate) columns: &'a [DialogColumn],
}

impl DialogTable<'_> {
    pub(crate) fn show(
        self,
        ui: &mut Ui,
        (kit, translator): (&Kit, &Translator),
        rows: &impl TableRows,
        current: usize,
    ) -> Option<RowRequest> {
        let label = translator.text(self.label);
        let selected = translator.text(MessageId::new("piece-selected"));
        let titles = self.columns.iter().map(|one| translator.text(one.title));
        let titles: Vec<_> = titles.collect();
        let columns: Vec<_> = self
            .columns
            .iter()
            .zip(&titles)
            .map(|(column, title)| Column {
                title,
                kind: column.kind,
                share: column.share,
            })
            .collect();
        let lines = u8::try_from(rows.count()).unwrap_or(u8::MAX);
        let lines = lines.saturating_add(1).min(ROWS_IN_VIEW);
        let height = kit.length(LengthToken::SizeRowDense) * f32::from(lines);
        let size = Vec2::new(ui.available_width(), height);
        let request = ui.allocate_ui(size, |ui| {
            ui.set_max_height(height);
            Table::new(self.id, &label, &columns, &selected).show(ui, kit, rows, Some(current))
        });
        match request.inner? {
            TableRequest::Open(row) => Some(RowRequest::Open(row)),
            TableRequest::Focus(row)
            | TableRequest::Choose(row)
            | TableRequest::Toggle(row)
            | TableRequest::Extend { focused: row, .. } => Some(RowRequest::Select(row)),
            TableRequest::Remove | TableRequest::Sort(_) | _ => None,
        }
    }
}
