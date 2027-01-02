// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The titles of the columns.

use std::f32::consts::PI;

use eframe::egui::Rect;
use eframe::egui::Ui;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use super::Column;
use super::Kept;
use super::Line;
use super::Shown;
use super::SortDirection;
use super::TableRequest;
use super::body;
use super::columns::Columns;
use crate::focus;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::text;

/// Whether every title shows in full in its place, also while the rows are sorted by it.
pub(super) fn shows_titles(ui: &Ui, kit: &Kit, columns: &[Column<'_>], places: &Columns) -> bool {
    let around = 2.0 * kit.length(LengthToken::Space2) + kit.length(LengthToken::SizeIconSmall);
    let mut columns = columns.iter().enumerate();
    columns.all(|(index, column)| {
        let font = kit.font(TextToken::CaptionStrong);
        let width = places.range(index).span() - around;
        !text::line(ui, column.title, font, width).elided
    })
}

impl Shown<'_> {
    /// Draws the header into `rect`; a click on a title sorts.
    pub(super) fn show_header(
        &self,
        ui: &mut Ui,
        rect: Rect,
        kept: &mut Kept,
    ) -> Option<TableRequest> {
        let kit = self.kit;
        for (index, column) in self.table.columns.iter().enumerate() {
            let cell = self.cell(rect, index);
            let mut place = cell.shrink2([kit.length(LengthToken::Space2), 0.0].into());
            let sorting = self.table.sorting.filter(|sorting| sorting.column == index);
            let colour = kit.colour(ColourToken::TableHeader);
            if let Some(sorting) = sorting {
                let width = kit.length(LengthToken::SizeIconSmall);
                let (title, mark) = place.split_left_right_at_x(place.right() - width);
                place = title;
                let turn = match sorting.direction {
                    SortDirection::Ascending => PI,
                    SortDirection::Descending => 0.0,
                };
                mark::paint_turned(ui.painter(), kit, mark, Mark::Expand, colour, turn);
            }
            let font = kit.font(TextToken::CaptionStrong);
            let title = text::line(ui, column.title, font, place.width());
            body::paint_cell(ui, place, column.kind, title, colour);
        }
        let line = kit.stroke(LengthToken::StrokeHairline, ColourToken::PanelSeparator);
        ui.painter().hline(rect.x_range(), rect.bottom(), line);
        let mut sorted = self.clicked_column(rect, kept);
        sorted = sorted.or(self.show_header_nodes(ui, rect));
        let current = self.cell(rect, self.column);
        if self.shows_focus(ui, Line::Header, self.column) {
            focus::paint_ring(ui, kit, current);
        }
        sorted.map(TableRequest::Sort)
    }
}
