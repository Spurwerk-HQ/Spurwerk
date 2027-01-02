// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rows of a table, drawn only where they are in view.

use std::sync::Arc;

use eframe::egui::Color32;
use eframe::egui::Galley;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use super::ColumnKind;
use super::Kept;
use super::Line;
use super::Shown;
use super::TableRequest;
use super::columns::Columns;
use crate::focus;
use crate::text;

impl Shown<'_> {
    /// Draws the rows of which `viewport` is in view at `body`.
    ///
    /// The places of the rows are taken from the first one in view, because the height of a long
    /// table leaves an `f32` too few digits for even rows.
    pub(super) fn show_rows(
        &self,
        ui: &mut Ui,
        body: Rect,
        viewport: Rect,
        kept: &mut Kept,
    ) -> Option<TableRequest> {
        let height = self.row.minimum.y;
        let count = self.rows.count();
        #[expect(clippy::cast_precision_loss, reason = "egui scrolls in f32")]
        ui.set_height(height * count as f32);
        ui.set_width(ui.available_width());

        let above = f64::from(viewport.top()) / f64::from(height);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the number of a row in view is not negative and below the count"
        )]
        let first = above.max(0.0).floor() as usize;
        #[expect(clippy::cast_precision_loss, reason = "a row number has few digits")]
        let place = |row: usize| {
            let top = (row as f64 - above) * f64::from(height);
            #[expect(clippy::cast_possible_truncation, reason = "egui draws in f32")]
            let top = body.top() + top as f32;
            Rect::from_x_y_ranges(body.x_range(), top..=top + height)
        };
        let in_view: Vec<_> = (first..count)
            .map(|row| (row, place(row)))
            .take_while(|(_, rect)| rect.top() < body.bottom())
            .collect();

        for (row, rect) in &in_view {
            self.show_row(ui, *row, *rect);
        }
        self.reveal(ui, kept, place);
        let clicked = self.click_on_row(ui, body, &in_view, kept);
        clicked.or(self.show_row_nodes(ui, &in_view, place, kept))
    }

    fn show_row(&self, ui: &Ui, row: usize, rect: Rect) {
        let kit = self.kit;
        let is_selected = self.rows.is_selected(row);
        let hovered = self.response.hover_pos().filter(|at| rect.contains(*at));
        let fill = if is_selected {
            Some(ColourToken::TableRowSelected)
        } else {
            hovered.map(|_| ColourToken::TableRowHover)
        };
        if let Some(fill) = fill {
            let mut area = rect;
            if is_selected {
                area.min.x = (area.min.x + Columns::leading(kit)).min(area.max.x);
            }
            ui.painter().rect_filled(area, 0.0, kit.colour(fill));
        }
        if hovered.is_some() {
            crate::hover::paint_outline(ui, kit, rect);
        }
        let colour = if is_selected {
            let mut bar = rect;
            bar.set_width(Columns::marker(kit).min(rect.width()));
            let indicator = kit.colour(ColourToken::TableIndicator);
            ui.painter().rect_filled(bar, 0.0, indicator);
            ColourToken::TableTextSelected
        } else {
            ColourToken::TextPrimary
        };
        for (index, column) in self.table.columns.iter().enumerate() {
            let cell = self.cell(rect, index);
            let place = cell.shrink2(vec2(kit.length(LengthToken::Space2), 0.0));
            let mut font = kit.font(match column.kind {
                ColumnKind::Text if is_selected && index == 0 => TextToken::BodyStrong,
                ColumnKind::Text => TextToken::Body,
                ColumnKind::Number => TextToken::Number,
            });
            font.size = self.row.font.size;
            let value = self.rows.text(row, index);
            let line = text::line(ui, &value, font, place.width());
            if line.elided && hovered.is_some_and(|at| cell.contains(at)) {
                Response::clone(&self.response).on_hover_text(value.as_ref());
            }
            paint_cell(ui, place, column.kind, line, kit.colour(colour));
        }
    }

    /// Brings the current row into view once after it became the current one, and shows the focus.
    fn reveal(&self, ui: &Ui, kept: &mut Kept, place: impl Fn(usize) -> Rect) {
        let Line::Row(row) = self.line else {
            return;
        };
        let id = self.rows.id(row);
        if kept.revealed != Some(id) {
            kept.revealed = Some(id);
            ui.scroll_to_rect(place(row), None);
        }
        if self.shows_focus(ui, self.line, self.column) {
            focus::paint_ring(ui, self.kit, self.cell(place(row), self.column));
        }
    }
}

/// Draws a text into a cell, numbers at its end.
pub(super) fn paint_cell(
    ui: &Ui,
    mut place: Rect,
    kind: ColumnKind,
    line: Arc<Galley>,
    colour: Color32,
) {
    if kind == ColumnKind::Number {
        place.min.x = place.max.x - line.size().x;
    }
    text::paint_line(ui, place, line, colour);
}
