// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A table as assistive technology reads it.
//!
//! The selected state stands on the row and on each cell, and the description repeats it in words:
//! the adapters pass on only one of them, depending on the platform and the role.

use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;

use super::Kept;
use super::Line;
use super::Shown;
use super::SortDirection;
use super::TableRequest;
use crate::window::has_assistive_technology;

impl Shown<'_> {
    /// Describes the table as a whole.
    pub(super) fn show_grid(&self, ui: &Ui) {
        let label = self.table.label;
        self.response
            .widget_info(|| WidgetInfo::labeled(Role::Grid, ui.is_enabled(), label));
        let current = match self.line {
            Line::Header => self.header_id(self.column),
            Line::Row(row) => self.cell_id(row, self.column),
        };
        ui.accesskit_node_builder(self.response.id, |node| {
            node.set_multiselectable();
            node.set_row_count(self.rows.count());
            node.set_column_count(self.table.columns.len());
            node.set_size_of_set(self.rows.count());
            node.set_active_descendant(current.accesskit_id());
        });
    }

    /// Describes the header in `rect`; returns the column that a click was asked for.
    pub(super) fn show_header_nodes(&self, ui: &mut Ui, rect: Rect) -> Option<usize> {
        if !has_assistive_technology(ui) {
            return None;
        }
        let id = self.response.id.with("header");
        let ui = self.row_ui(ui, id, rect);
        let mut asked = None;
        for (index, column) in self.table.columns.iter().enumerate() {
            let sorting = self.table.sorting.filter(|sorting| sorting.column == index);
            let label = sorting.map_or(column.title, |sorting| sorting.label);
            let id = self.header_id(index);
            show_cell(&ui, id, self.cell(rect, index), Role::ColumnHeader, label);
            ui.accesskit_node_builder(id, |node| {
                node.set_column_index(index);
                node.add_action(Action::Click);
                if let Some(sorting) = sorting {
                    node.set_sort_direction(match sorting.direction {
                        SortDirection::Ascending => accesskit::SortDirection::Ascending,
                        SortDirection::Descending => accesskit::SortDirection::Descending,
                    });
                }
            });
            if is_asked(&ui, id, Action::Click) {
                asked = Some(index);
            }
        }
        asked
    }

    /// Describes the rows in view and the current one; returns what was asked of them.
    pub(super) fn show_row_nodes(
        &mut self,
        ui: &mut Ui,
        in_view: &[(usize, Rect)],
        place: impl Fn(usize) -> Rect,
        kept: &mut Kept,
    ) -> Option<TableRequest> {
        if !has_assistive_technology(ui) {
            return None;
        }
        let mut asked = None;
        for (row, rect) in in_view {
            asked = asked.or(self.show_row_node(ui, *row, *rect, kept));
        }
        if let Line::Row(current) = self.line
            && !in_view.iter().any(|(row, _)| *row == current)
        {
            asked = asked.or(self.show_row_node(ui, current, place(current), kept));
        }
        asked
    }

    fn show_row_node(
        &mut self,
        ui: &mut Ui,
        row: usize,
        rect: Rect,
        kept: &mut Kept,
    ) -> Option<TableRequest> {
        let is_selected = self.rows.is_selected(row);
        let describe = |node: &mut accesskit::Node| {
            node.set_row_index(row);
            node.set_position_in_set(row + 1);
            node.set_size_of_set(self.rows.count());
            node.set_selected(is_selected);
            if is_selected {
                node.set_description(self.table.selected);
            }
        };
        let id = self.row_id(row);
        let ui = self.row_ui(ui, id, rect);
        let texts: Vec<_> = (0..self.table.columns.len())
            .map(|column| self.rows.text(row, column))
            .collect();
        ui.accesskit_node_builder(id, |node| {
            describe(node);
            node.set_label(texts.join(", "));
        });
        let mut asked = None;
        for (column, text) in texts.iter().enumerate() {
            let id = self.cell_id(row, column);
            // The inner scroll area consumes egui scroll requests even for a row already in it.
            if self.body.contains_rect(rect) && is_asked(&ui, id, Action::ScrollIntoView) {
                ui.input_mut(|input| {
                    input.consume_accesskit_action_requests(id, |request| {
                        request.action == Action::ScrollIntoView
                    });
                });
                self.panel_target = Some(rect);
            }
            show_cell(&ui, id, self.cell(rect, column), Role::GridCell, text);
            ui.accesskit_node_builder(id, |node| {
                describe(node);
                node.set_column_index(column);
                node.add_action(Action::Click);
                node.add_action(Action::Focus);
            });
            let request = if is_asked(&ui, id, Action::Click) {
                TableRequest::Choose(row)
            } else if is_asked(&ui, id, Action::Focus) {
                TableRequest::Focus(row)
            } else {
                continue;
            };
            kept.column = column;
            kept.is_in_header = false;
            self.start_range(kept, row);
            self.response.request_focus();
            asked = Some(request);
        }
        asked
    }

    fn header_id(&self, column: usize) -> Id {
        self.response.id.with(("header", column))
    }

    fn cell_id(&self, row: usize, column: usize) -> Id {
        self.row_id(row).with(column)
    }

    /// A place for the cells of a row with a node of its own.
    fn row_ui(&self, ui: &mut Ui, id: Id, rect: Rect) -> Ui {
        ui.new_child(
            UiBuilder::new()
                .scope_id(id)
                .max_rect(rect)
                .accessibility_parent(self.response.id)
                .accessibility_role(Role::Row),
        )
    }
}

/// Describes a cell with a text of its own.
fn show_cell(ui: &Ui, id: Id, rect: Rect, role: Role, text: &str) {
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), text));
}

fn is_asked(ui: &Ui, id: Id, action: Action) -> bool {
    ui.input(|input| input.has_accesskit_action_request(id, action))
}
