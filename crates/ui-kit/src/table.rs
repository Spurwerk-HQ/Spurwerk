// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The table (design system 12 §5).
//!
//! The table is one element with one focus. Assistive technology reads the current cell as its
//! active descendant, because egui drops the focus of an element that it does not draw.

use std::borrow::Cow;
use std::ops::RangeInclusive;

use eframe::egui::AsIdSalt;
use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::style::ScrollAnimation;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_theme::api::LengthToken;

use crate::context_menu::MenuPlace;
use crate::focus;
use crate::kit::Kit;
use crate::state;
use crate::type_ahead::TypeAhead;

mod body;
mod columns;
mod header;
mod keyboard;
mod nodes;
mod pointer;
mod single;
#[cfg(test)]
mod tests;

use columns::Columns;

/// The keys that the table keeps for itself.
const HELD_KEYS: EventFilter = EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: false,
};

/// What a table shows, asked only for the rows in view.
pub trait TableRows {
    /// How many rows there are.
    fn count(&self) -> usize;

    /// An ID of the object in the row at `row`, which stays the same when the rows are sorted.
    fn id(&self, row: usize) -> u64;

    /// The text at `row` and `column`.
    fn text(&self, row: usize, column: usize) -> Cow<'_, str>;

    /// Whether the row at `row` is selected.
    fn is_selected(&self, row: usize) -> bool;
}

/// What the cells of a column hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    /// Words, aligned at the start.
    Text,
    /// Numbers, aligned at the end.
    Number,
}

/// A column of a table.
#[derive(Clone, Copy, Debug)]
pub struct Column<'a> {
    /// The title in the header.
    pub title: &'a str,
    /// What its cells hold.
    pub kind: ColumnKind,
    /// How much of the width it gets, compared with the other columns.
    pub share: f32,
}

/// The order of the rows by a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    /// The least value comes first.
    Ascending,
    /// The greatest value comes first.
    Descending,
}

/// By what the rows are sorted.
#[derive(Clone, Copy, Debug)]
pub struct Sorting<'a> {
    /// The index of the column.
    pub column: usize,
    /// The order of its values.
    pub direction: SortDirection,
    /// The title of the column and the order in words, for assistive technology.
    pub label: &'a str,
}

/// What the user wants to do with the rows of a table.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TableRequest {
    /// Makes a row the current one and leaves the selection as it is.
    Focus(usize),
    /// Makes a row the current one and the only selected one.
    Choose(usize),
    /// Makes a row the current one and adds it to the selection or takes it out.
    Toggle(usize),
    /// Selects these rows and nothing else.
    Extend {
        /// The rows from the first to the last.
        rows: RangeInclusive<usize>,
        /// The row that becomes the current one.
        focused: usize,
    },
    /// Opens a row.
    Open(usize),
    /// Removes the selected rows.
    Remove,
    /// Sorts by a column, the other way round if the rows are sorted by it already.
    Sort(usize),
    /// Opens the context menu of a row, only in a table that has one.
    Menu {
        /// The row under the pointer, or else the current one.
        row: usize,
        /// Where the menu opens.
        place: MenuPlace,
    },
}

/// Whether the rows of a table have a context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowMenu {
    None,
    Offered,
}

/// Rows of objects with their properties.
#[derive(Clone, Copy, Debug)]
#[must_use = "a table does nothing until it is shown"]
pub struct Table<'a> {
    key: IdSalt,
    label: &'a str,
    columns: &'a [Column<'a>],
    selected: &'a str,
    sorting: Option<Sorting<'a>>,
    focus: TableFocus,
    menu: RowMenu,
}

/// Whether the table takes the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TableFocus {
    Left,
    Taken,
}

/// Where the current cell is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Header,
    Row(usize),
}

/// What the table keeps while it is on the screen.
#[derive(Clone, Debug, Default)]
struct Kept {
    column: usize,
    is_in_header: bool,
    /// The row where a range of rows starts, with the ID that tells whether it still stands there.
    anchor: Option<(usize, u64)>,
    /// Selection can reflow the commands above the current row.
    revealed: Option<(u64, bool)>,
    typed: TypeAhead,
}

/// The table in one pass.
struct Shown<'a> {
    row: ControlLayout,
    table: Table<'a>,
    kit: &'a Kit,
    rows: &'a dyn TableRows,
    columns: Columns,
    response: Response,
    body: Rect,
    panel_target: Option<Rect>,
    line: Line,
    column: usize,
}

impl<'a> Table<'a> {
    /// A table called `label` with a key that is unique among the elements beside it.
    ///
    /// `selected` is the word that assistive technology says of a selected row.
    pub fn new(
        key: impl AsIdSalt,
        label: &'a str,
        columns: &'a [Column<'a>],
        selected: &'a str,
    ) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            columns,
            selected,
            sorting: None,
            focus: TableFocus::Left,
            menu: RowMenu::None,
        }
    }

    /// How many of `columns`, from the first on, show their whole titles in the width of `ui`;
    /// at least one.
    #[must_use]
    pub fn columns_that_fit(ui: &Ui, kit: &Kit, columns: &[Column<'_>]) -> usize {
        let width = ui.available_rect_before_wrap().x_range();
        let counts = (1..=columns.len()).rev();
        let mut counts = counts.filter(|count| {
            let leading = columns.get(..*count).unwrap_or_default();
            header::shows_titles(ui, kit, leading, &Columns::share(leading, width, kit))
        });
        counts.next().unwrap_or(1)
    }

    /// Puts the focus into the table.
    pub const fn focused(mut self) -> Self {
        self.focus = TableFocus::Taken;
        self
    }

    /// Lets the user ask for a context menu of the rows.
    pub const fn with_menu(mut self) -> Self {
        self.menu = RowMenu::Offered;
        self
    }

    /// Says by what the rows are sorted.
    pub const fn sorting(mut self, sorting: Sorting<'a>) -> Self {
        self.sorting = Some(sorting);
        self
    }

    /// Fills the rest of `ui` with the table, whose current row is `focused`.
    pub fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        rows: &dyn TableRows,
        focused: Option<usize>,
    ) -> Option<TableRequest> {
        let id = ui.make_persistent_id(self.key);
        let (_, rect) = ui.allocate_space(ui.available_size());
        let mut kept: Kept = state::take(ui, id).unwrap_or_default();
        if self.focus == TableFocus::Taken {
            focus::move_to(ui, id);
        }
        let response = ui.interact(rect, id, Sense::click());
        let mut row = ControlLayout::new(ui, ControlRole::TableRow);
        row.minimum.y = row.minimum.y.max(kit.length(LengthToken::SizeRowDense));
        let row_height = row.minimum.y;
        let (header, body) = rect.split_top_bottom_at_y(rect.top() + row_height);
        let current = focused.unwrap_or_default();
        let is_in_header = kept.is_in_header || rows.count() == 0;
        let mut shown = Shown {
            row,
            table: self,
            kit,
            rows,
            columns: Columns::share(self.columns, header.x_range(), kit),
            response,
            body,
            panel_target: None,
            line: if is_in_header {
                Line::Header
            } else {
                Line::Row(current.min(rows.count().saturating_sub(1)))
            },
            column: kept.column.min(self.columns.len().saturating_sub(1)),
        };
        let mut request = None;
        if shown.response.has_focus() {
            focus::hold(ui, id, HELD_KEYS);
            request = shown.follow_keys(ui, &mut kept, body.height() / row_height);
        }
        shown.show_grid(ui);
        request = request.or(shown.show_header(ui, header, &mut kept));
        let builder = UiBuilder::new().id_salt((id, "rows")).max_rect(body);
        let mut ui = ui.new_child(builder);
        let area = ScrollArea::vertical().auto_shrink(false);
        let asked = area.show_viewport(&mut ui, |ui, viewport| {
            shown.show_rows(ui, viewport, &mut kept)
        });
        request = request.or(asked.inner);
        let entered = shown.entered();
        if entered && rect.height() <= ui.clip_rect().height() {
            ui.scroll_to_rect(rect, None);
        } else if let Some(target) = shown.panel_target {
            ui.scroll_to_rect_animation(target, None, ScrollAnimation::none());
        } else if entered || kept.is_in_header && !is_in_header {
            ui.scroll_to_rect(header, None);
        }
        state::keep(&ui, id, kept);
        request
    }
}

impl Shown<'_> {
    fn entered(&self) -> bool {
        self.table.focus == TableFocus::Taken || self.response.gained_focus()
    }

    /// The ID of a row, which stays with its object.
    fn row_id(&self, row: usize) -> Id {
        self.response.id.with(("row", self.rows.id(row)))
    }

    /// Whether the cell in `line` and `column` shows the focus indicator.
    fn shows_focus(&self, ui: &Ui, line: Line, column: usize) -> bool {
        let is_current = self.line == line && self.column == column;
        is_current && self.kit.shows_focus(ui, &self.response)
    }

    /// The cell of a row or of the header in `rect`.
    fn cell(&self, rect: Rect, column: usize) -> Rect {
        Rect::from_x_y_ranges(self.columns.range(column), rect.y_range())
    }
}
