// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-selection projections of read-only product data.

use eframe::egui::Ui;
use flieder_egui::ControlLayout;
use flieder_egui::collections::{Collection, Column, Request, Selection, State};
use flieder_egui::design::ControlRole;

use super::{ColumnKind, Table, TableFocus, TableRequest, TableRows};
use crate::kit::Kit;
use crate::state;

impl Table<'_> {
    /// Shows a single-choice table with fixed ordering and a lookup from object ID to visible row.
    pub fn show_single(
        self,
        ui: &mut Ui,
        kit: &Kit,
        rows: &dyn TableRows,
        focused: Option<usize>,
        position: impl Fn(u64) -> Option<usize>,
    ) -> Option<TableRequest> {
        let layout = ControlLayout::new(ui, ControlRole::TableRow);
        let scroll = ui.spacing().scroll;
        let reserve = scroll.allocated_width().max(scroll.bar_width);
        let minimum = self.columns.iter().fold(reserve, |width, _| {
            width + layout.minimum.x + layout.size.gap
        });
        if minimum > ui.available_width()
            || self.sorting.is_some()
            || self.menu == super::RowMenu::Offered
            || kit.pose().is_some()
            || kit.theme().brand_mode().is_none()
        {
            return self.show(ui, kit, rows, focused);
        }
        let columns = self
            .columns
            .iter()
            .map(|column| {
                let item = Column::new(column.title).try_weight(column.share)?;
                Ok(match column.kind {
                    ColumnKind::Text => item,
                    ColumnKind::Number => item.numeric(),
                })
            })
            .collect::<Result<Vec<_>, flieder_egui::collections::InvalidWeight>>();
        let Ok(columns) = columns else {
            return self.show(ui, kit, rows, focused);
        };
        let id = ui.make_persistent_id(self.key);
        let mut saved = state::take(ui, id).unwrap_or_else(|| State::new(Selection::Single));
        let key = |index| rows.id(index);
        let mut frame = saved.indexed(rows.count(), &key, &position, None);
        if let Some(row) = focused.filter(|row| *row < rows.count())
            && frame.current() != Some(rows.id(row))
        {
            frame.focus(rows.id(row));
        }
        let table = Collection::table(id, self.label, &columns)
            .cell_navigation()
            .selected_description(self.selected)
            .with_row_name(&|parts| parts.join(", "));
        let result = frame.show_external(
            ui,
            table,
            |key| position(key).is_some_and(|row| rows.is_selected(row)),
            |key, column| position(key).map_or_else(Default::default, |row| rows.text(row, column)),
        );
        if self.focus == TableFocus::Taken {
            result.response.request_focus();
        }
        state::keep(ui, id, saved);
        if let Some(key) = result.opened {
            return position(key).map(TableRequest::Open);
        }
        result
            .requests
            .into_iter()
            .rev()
            .find_map(|request| match request {
                Request::Focus(key) => position(key).map(TableRequest::Focus),
                Request::Choose(key) => position(key).map(TableRequest::Choose),
                Request::Toggle(_) | Request::Extend { .. } | Request::Remove | _ => None,
            })
    }
}
