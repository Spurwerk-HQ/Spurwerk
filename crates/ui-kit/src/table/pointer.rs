// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the pointer does in a table.

use eframe::egui::Rect;
use eframe::egui::Ui;

use super::Kept;
use super::Line;
use super::Shown;
use super::TableRequest;

impl Shown<'_> {
    /// The column of the header in `rect` that was clicked.
    pub(super) fn clicked_column(&self, rect: Rect, kept: &mut Kept) -> Option<usize> {
        let at = self.response.interact_pointer_pos()?;
        if !self.response.clicked() || !rect.contains(at) {
            return None;
        }
        self.response.request_focus();
        kept.column = self.columns.at(at.x);
        kept.is_in_header = true;
        Some(kept.column)
    }

    /// What a click on one of the drawn `rows` in `body` asks for.
    pub(super) fn click_on_row(
        &self,
        ui: &Ui,
        body: Rect,
        rows: &[(usize, Rect)],
        kept: &mut Kept,
    ) -> Option<TableRequest> {
        let at = self.response.interact_pointer_pos()?;
        if !self.response.clicked() || !body.contains(at) {
            return None;
        }
        self.response.request_focus();
        let (row, _) = *rows.iter().find(|(_, rect)| rect.contains(at))?;
        kept.column = self.columns.at(at.x);
        kept.is_in_header = false;
        if self.response.double_clicked() {
            return Some(TableRequest::Open(row));
        }
        let modifiers = ui.input(|input| input.modifiers);
        if modifiers.shift {
            let current = match self.line {
                Line::Header => row,
                Line::Row(current) => current,
            };
            return Some(self.extend(kept, current, row));
        }
        self.start_range(kept, row);
        Some(if modifiers.command {
            TableRequest::Toggle(row)
        } else {
            TableRequest::Choose(row)
        })
    }
}
