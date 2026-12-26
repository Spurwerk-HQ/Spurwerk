// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the keys do in a table.

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Ui;

use super::Kept;
use super::Line;
use super::Shown;
use super::TableRequest;
use crate::keys;

impl Shown<'_> {
    /// Moves the current cell and returns what the keys ask for; `page` is the number of rows in
    /// view.
    pub(super) fn follow_keys(&self, ui: &Ui, kept: &mut Kept, page: f32) -> Option<TableRequest> {
        let last_column = self.columns_count().saturating_sub(1);
        if keys::take(ui, Key::ArrowRight) {
            kept.column = last_column.min(self.column + 1);
        }
        if keys::take(ui, Key::ArrowLeft) {
            kept.column = self.column.saturating_sub(1);
        }
        match self.line {
            Line::Header => self.follow_header_keys(ui, kept),
            Line::Row(row) => self
                .follow_row_keys(ui, kept, row)
                .or_else(|| self.move_by_keys(ui, kept, row, page)),
        }
    }

    fn columns_count(&self) -> usize {
        self.table.columns.len()
    }

    fn follow_header_keys(&self, ui: &Ui, kept: &mut Kept) -> Option<TableRequest> {
        if keys::take_activation(ui) {
            return Some(TableRequest::Sort(self.column));
        }
        let enters = keys::take(ui, Key::ArrowDown) && self.rows.count() > 0;
        kept.is_in_header = !enters;
        enters.then_some(TableRequest::Focus(0))
    }

    /// The keys that act on the current row.
    fn follow_row_keys(&self, ui: &Ui, kept: &mut Kept, row: usize) -> Option<TableRequest> {
        if keys::take(ui, Key::Enter) {
            return Some(TableRequest::Open(row));
        }
        if keys::take(ui, Key::Delete) || keys::take(ui, Key::Backspace) {
            return Some(TableRequest::Remove);
        }
        if keys::take_with(ui, Modifiers::COMMAND, Key::Space) {
            self.start_range(kept, row);
            return Some(TableRequest::Toggle(row));
        }
        let now = ui.input(|input| input.time);
        if !kept.typed.is_running(now) && keys::take(ui, Key::Space) {
            self.start_range(kept, row);
            return Some(TableRequest::Choose(row));
        }
        let count = self.rows.count();
        let text_of = |row| self.rows.text(row, self.column);
        let found = kept.typed.follow(ui, row, count, text_of)?;
        self.start_range(kept, found);
        Some(TableRequest::Focus(found))
    }

    /// The keys that lead to another row, with Shift selecting the rows on the way.
    fn move_by_keys(
        &self,
        ui: &Ui,
        kept: &mut Kept,
        row: usize,
        page: f32,
    ) -> Option<TableRequest> {
        let last = self.rows.count().saturating_sub(1);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the number of rows in view is small and not negative"
        )]
        let page = (page.floor() as usize).saturating_sub(1).max(1);
        if row == 0 && keys::take(ui, Key::ArrowUp) {
            kept.is_in_header = true;
            return None;
        }
        let ways = [
            (Key::ArrowDown, last.min(row + 1)),
            (Key::ArrowUp, row.saturating_sub(1)),
            (Key::Home, 0),
            (Key::End, last),
            (Key::PageDown, last.min(row + page)),
            (Key::PageUp, row.saturating_sub(page)),
        ];
        for (key, to) in ways {
            if keys::take(ui, key) {
                self.start_range(kept, to);
                return Some(TableRequest::Focus(to));
            }
            if keys::take_with(ui, Modifiers::SHIFT, key) {
                return Some(self.extend(kept, row, to));
            }
        }
        None
    }

    /// Lets the next range of rows start at `row`.
    pub(super) fn start_range(&self, kept: &mut Kept, row: usize) {
        kept.anchor = Some((row, self.rows.id(row)));
    }

    /// Selects the rows from the start of the range, or from `row`, to `to`.
    pub(super) fn extend(&self, kept: &mut Kept, row: usize, to: usize) -> TableRequest {
        let count = self.rows.count();
        let stands = |(row, id): &(usize, u64)| *row < count && self.rows.id(*row) == *id;
        if !kept.anchor.as_ref().is_some_and(stands) {
            self.start_range(kept, row);
        }
        let from = kept.anchor.map_or(row, |(row, _)| row);
        TableRequest::Extend {
            rows: from.min(to)..=from.max(to),
            focused: to,
        }
    }
}
