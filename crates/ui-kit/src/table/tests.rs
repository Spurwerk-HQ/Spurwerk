// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

mod indexed;

use std::borrow::Cow;
use std::collections::BTreeSet;

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit::harness;

const COLUMNS: [Column<'static>; 2] = [
    Column {
        title: "Name",
        kind: ColumnKind::Text,
        share: 2.0,
    },
    Column {
        title: "Length",
        kind: ColumnKind::Number,
        share: 1.0,
    },
];

/// Numbered rows, the first one at the top or at the bottom.
#[derive(Debug)]
struct Desk {
    count: usize,
    selected: BTreeSet<u64>,
    focused: Option<u64>,
    is_reversed: bool,
    requests: Vec<TableRequest>,
    drawn: std::cell::Cell<usize>,
}

impl Desk {
    fn new(count: usize) -> Self {
        Self {
            count,
            selected: BTreeSet::new(),
            focused: None,
            is_reversed: false,
            requests: Vec::new(),
            drawn: std::cell::Cell::default(),
        }
    }

    fn row_of(&self, id: u64) -> usize {
        let place = usize::try_from(id).unwrap();
        if self.is_reversed {
            self.count - 1 - place
        } else {
            place
        }
    }

    fn follow(&mut self, request: TableRequest) {
        match &request {
            TableRequest::Focus(row) => self.focused = Some(self.id(*row)),
            TableRequest::Choose(row) => {
                self.focused = Some(self.id(*row));
                self.selected = [self.id(*row)].into();
            }
            TableRequest::Toggle(row) => {
                let id = self.id(*row);
                self.focused = Some(id);
                if !self.selected.remove(&id) {
                    self.selected.insert(id);
                }
            }
            TableRequest::Extend { rows, focused } => {
                self.focused = Some(self.id(*focused));
                self.selected = rows.clone().map(|row| self.id(row)).collect();
            }
            TableRequest::Open(_) | TableRequest::Remove | TableRequest::Menu { .. } => {}
            TableRequest::Sort(_) => self.is_reversed = !self.is_reversed,
        }
        self.requests.push(request);
    }
}

impl TableRows for Desk {
    fn count(&self) -> usize {
        self.count
    }

    fn id(&self, row: usize) -> u64 {
        let row = if self.is_reversed {
            self.count - 1 - row
        } else {
            row
        };
        u64::try_from(row).unwrap()
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        self.drawn.set(self.drawn.get() + 1);
        let id = self.id(row);
        match column {
            0 => format!("Track {id}").into(),
            _ => format!("{} mm", id * 10).into(),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        self.selected.contains(&self.id(row))
    }
}

fn table(count: usize) -> Harness<'static, Desk> {
    let mut harness = harness(Platform::Windows, Desk::new(count), |ui, kit, desk| {
        let focused = desk.focused.map(|id| desk.row_of(id));
        let sorting = Sorting {
            column: 0,
            direction: if desk.is_reversed {
                SortDirection::Descending
            } else {
                SortDirection::Ascending
            },
            label: "Name, sorted",
        };
        let table = Table::new("table", "Objects", &COLUMNS, "Selected").sorting(sorting);
        if let Some(request) = table.show(ui, kit, desk, focused) {
            desk.follow(request);
        }
    });
    harness.run();
    harness
}

fn press(harness: &mut Harness<'_, Desk>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

/// Presses keys without modifiers after the table got the focus.
fn enter(harness: &mut Harness<'_, Desk>, keys: &[Key]) {
    press(harness, Modifiers::NONE, Key::Tab);
    for key in keys {
        press(harness, Modifiers::NONE, *key);
    }
}

fn selected(harness: &Harness<'_, Desk>) -> Vec<u64> {
    harness.state().selected.iter().copied().collect()
}

/// The name of what a screen reader reads as focused.
fn current(harness: &Harness<'_, Desk>) -> Option<String> {
    let grid = harness.get_by_role(Role::Grid);
    let node = grid.accesskit_node();
    assert!(node.is_focused() || node.data().active_descendant().is_some());
    let wanted = node.data().active_descendant()?;
    let mut nodes = grid.children_recursive();
    let cell = nodes.find(|cell| cell.accesskit_node().locate().0 == wanted)?;
    cell.accesskit_node().label()
}

#[test]
fn the_nodes_are_a_grid_of_rows_and_cells() {
    let mut harness = table(3);
    harness.state_mut().selected = [1].into();
    harness.run();
    let grid = harness.get_by_role_and_label(Role::Grid, "Objects");
    assert_eq!(grid.accesskit_node().data().row_count(), Some(3));
    let row = harness.get_by_role_and_label(Role::Row, "Track 1, 10 mm");
    let row = row.accesskit_node();
    assert_eq!(row.data().is_selected(), Some(true));
    assert_eq!(row.data().description(), Some("Selected"));
    let cell = harness.get_by_role_and_label(Role::GridCell, "10 mm");
    let cell = cell.accesskit_node();
    assert_eq!(cell.data().is_selected(), Some(true));
    assert_eq!(cell.data().position_in_set(), Some(1));
    assert_eq!(row.data().position_in_set(), Some(1));
    let first = harness.get_by_role_and_label(Role::GridCell, "Track 0");
    assert_eq!(first.accesskit_node().data().position_in_set(), Some(0));
    harness.get_by_role_and_label(Role::ColumnHeader, "Name, sorted");
    harness.get_by_role_and_label(Role::ColumnHeader, "Length");
}

#[test]
fn arrows_move_between_cells() {
    let mut harness = table(3);
    enter(&mut harness, &[]);
    assert_eq!(current(&harness).as_deref(), Some("Track 0"));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(current(&harness).as_deref(), Some("10 mm"));
    press(&mut harness, Modifiers::NONE, Key::End);
    assert_eq!(current(&harness).as_deref(), Some("20 mm"));
    press(&mut harness, Modifiers::NONE, Key::Home);
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(current(&harness).as_deref(), Some("Length"));
    assert_eq!(selected(&harness), [0_u64; 0]);
}

#[test]
fn space_and_the_modifiers_select() {
    let mut harness = table(5);
    enter(&mut harness, &[Key::ArrowDown, Key::Space]);
    assert_eq!(selected(&harness), [1]);
    press(&mut harness, Modifiers::SHIFT, Key::ArrowDown);
    press(&mut harness, Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(selected(&harness), [1, 2, 3]);
    press(&mut harness, Modifiers::SHIFT, Key::Home);
    assert_eq!(selected(&harness), [0, 1]);
    press(&mut harness, Modifiers::NONE, Key::End);
    press(&mut harness, Modifiers::COMMAND, Key::Space);
    assert_eq!(selected(&harness), [0, 1, 4]);
    press(&mut harness, Modifiers::COMMAND, Key::Space);
    assert_eq!(selected(&harness), [0, 1]);
}

#[test]
fn enter_opens_a_row_and_sorts_in_the_header() {
    let mut harness = table(5);
    enter(&mut harness, &[Key::ArrowDown, Key::Enter]);
    assert_eq!(
        harness.state().requests.last(),
        Some(&TableRequest::Open(1))
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        harness.state().requests.last(),
        Some(&TableRequest::Sort(1))
    );
}

#[test]
fn the_current_cell_stays_with_its_object_after_sorting() {
    let mut harness = table(1000);
    enter(&mut harness, &[Key::ArrowDown]);
    harness.state_mut().is_reversed = true;
    harness.run();
    assert_eq!(current(&harness).as_deref(), Some("Track 1"));
    let cell = harness.get_by_role_and_label(Role::GridCell, "Track 1");
    let position = harness.state().row_of(1);
    assert_eq!(
        cell.accesskit_node().data().position_in_set(),
        Some(position)
    );
}

#[test]
fn typing_leads_to_the_row() {
    let mut harness = table(5000);
    enter(&mut harness, &[]);
    harness.event(Event::Text("track 432".to_owned()));
    harness.run();
    assert_eq!(current(&harness).as_deref(), Some("Track 432"));
}

#[test]
fn clicks_select_rows_and_sort() {
    let mut harness = table(5);
    harness.get_by_label("Track 1").click();
    harness.run();
    assert_eq!(selected(&harness), [1]);
    harness
        .get_by_label("Track 3")
        .click_modifiers(Modifiers::COMMAND);
    harness.run();
    assert_eq!(selected(&harness), [1, 3]);
    harness
        .get_by_label("Track 4")
        .click_modifiers(Modifiers::SHIFT);
    harness.run();
    assert_eq!(selected(&harness), [3, 4]);
    harness.get_by_label("Name, sorted").click();
    harness.run();
    assert!(harness.state().is_reversed);
}

#[test]
fn assistive_technology_selects_and_moves() {
    let mut harness = table(5);
    harness.get_by_label("Track 2").click_accesskit();
    harness.run();
    assert_eq!(selected(&harness), [2]);
    harness.get_by_label("30 mm").focus();
    harness.run();
    assert_eq!(current(&harness).as_deref(), Some("30 mm"));
    assert_eq!(selected(&harness), [2]);
}

#[test]
fn a_long_table_asks_only_for_the_rows_in_view() {
    let mut harness = table(100_000);
    enter(&mut harness, &[Key::End]);
    assert_eq!(current(&harness).as_deref(), Some("Track 99999"));
    let last = harness.get_by_label("Track 99999");
    assert_eq!(last.accesskit_node().data().position_in_set(), Some(99_999));
    assert_eq!(last.accesskit_node().data().size_of_set(), Some(100_000));
    let last = last.rect();
    let above = harness.get_by_label("Track 99998").rect();
    assert!((last.top() - above.bottom()).abs() < 0.01);
    assert!(last.bottom() <= harness.ctx.content_rect().bottom() + 0.5);
    harness.state().drawn.set(0);
    harness.step();
    assert!(harness.state().drawn.get() < 200);
}

#[test]
fn a_table_without_rows_keeps_its_header() {
    let mut harness = table(0);
    enter(&mut harness, &[Key::ArrowDown]);
    assert_eq!(current(&harness).as_deref(), Some("Name, sorted"));
}

#[test]
fn columns_whose_titles_do_not_fit_are_left_out_from_the_end() {
    let counts = [400.0, 120.0, 40.0].map(|width| {
        let mut harness = harness(Platform::Windows, 0, |ui, kit, count| {
            ui.set_max_width(width);
            *count = Table::columns_that_fit(ui, kit, &COLUMNS);
        });
        harness.run();
        *harness.state()
    });
    assert_eq!(counts, [2, 1, 1]);
}

/// The table is taller than its panel, with more rows than fit in the table.
fn short_panel() -> Harness<'static, (Desk, Rect)> {
    let mut harness = harness(
        Platform::Windows,
        (Desk::new(8), Rect::NOTHING),
        |ui, kit, (desk, panel)| {
            let row = kit.length(LengthToken::SizeRowDense);
            let area = ScrollArea::vertical().max_height(row * 1.5);
            let shown = area.show(ui, |ui| {
                ui.set_height(row * 4.0);
                let focused = desk.focused.map(|id| desk.row_of(id));
                let table = Table::new("table", "Objects", &COLUMNS, "Selected");
                if let Some(request) = table.show(ui, kit, desk, focused) {
                    desk.follow(request);
                }
            });
            *panel = shown.inner_rect;
        },
    );
    harness.run();
    harness
}

fn assert_in_view(harness: &Harness<'_, (Desk, Rect)>, label: &str) {
    let panel = harness.state().1;
    let cell = harness.get_by_label(label).rect();
    assert!(
        panel.contains_rect(cell),
        "{label} at {cell:?} outside {panel:?}"
    );
}

#[test]
fn scrolling_to_a_cell_reveals_it_in_the_panel() {
    let mut harness = short_panel();
    harness.get_by_label("Track 1").scroll_to_me();
    harness.run();
    assert_in_view(&harness, "Track 1");
    assert_eq!(harness.state().0.requests, []);
}

#[test]
fn the_current_cell_stays_in_view_in_a_scrolling_panel() {
    let mut harness = short_panel();
    for (key, label) in [
        (Key::Tab, "Track 0"),
        (Key::ArrowDown, "Track 1"),
        (Key::ArrowDown, "Track 2"),
        (Key::ArrowDown, "Track 3"),
        (Key::ArrowDown, "Track 4"),
        (Key::End, "Track 7"),
        (Key::Home, "Track 0"),
        (Key::ArrowUp, "Name"),
        (Key::ArrowDown, "Track 0"),
    ] {
        harness.key_press(key);
        harness.run();
        assert_in_view(&harness, label);
    }
}
