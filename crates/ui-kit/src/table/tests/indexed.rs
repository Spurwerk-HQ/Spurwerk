// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Flieder's indexed projection with the product table's row and selection model.

use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use flieder_egui::collections::Collection;
use flieder_egui::collections::Column;
use flieder_egui::collections::Direction;
use flieder_egui::collections::Request;
use flieder_egui::collections::Selection;
use flieder_egui::collections::Sort;
use flieder_egui::collections::State;

use super::Desk;
use crate::platform::Platform;
use crate::table::TableRequest;
use crate::table::TableRows;
use crate::test_kit;

const ROWS: usize = 100_000;

struct View {
    desk: Desk,
    state: State<u64>,
    menu: Option<u64>,
}

impl View {
    fn project(&mut self, count: usize, order: Direction) {
        self.desk.count = count;
        self.desk.is_reversed = order == Direction::Descending;
    }

    fn show(&mut self, ui: &mut Ui) {
        let rows = &mut self.desk;
        rows.drawn.set(0);
        let columns = [
            Column::new("Name").sortable("Name, ascending", "Name, descending"),
            Column::new("Length")
                .numeric()
                .try_weight(3.0)
                .expect("positive column weight"),
        ];
        let borrowed: &dyn TableRows = rows;
        let key = |i| borrowed.id(i);
        let position = |id| {
            usize::try_from(id)
                .ok()
                .filter(|&i| i < borrowed.count())
                .map(|_| rows.row_of(id))
        };
        let direction = if rows.is_reversed {
            Direction::Descending
        } else {
            Direction::Ascending
        };
        let sort = Some(Sort {
            column: 0,
            direction,
        });
        let mut projection = self.state.indexed(borrowed.count(), &key, &position, sort);
        let view = Collection::table(Id::unique("objects"), "Objects", &columns)
            .cell_navigation()
            .with_menu()
            .selected_description("Ausgewählt")
            .with_row_name(&|parts| parts.join(", "));
        let result = projection.show_external(
            ui,
            view,
            |key| borrowed.is_selected(rows.row_of(key)),
            |key, column| borrowed.text(rows.row_of(key), column),
        );
        assert!(rows.drawn.get() < 100, "only visible cells are read");
        for request in result.requests {
            let action = match request {
                Request::Focus(key) => TableRequest::Focus(rows.row_of(key)),
                Request::Choose(key) => TableRequest::Choose(rows.row_of(key)),
                Request::Toggle(key) => TableRequest::Toggle(rows.row_of(key)),
                Request::Extend {
                    anchor, focused, ..
                } => {
                    let start = rows.row_of(anchor);
                    let end = rows.row_of(focused);
                    TableRequest::Extend {
                        rows: start.min(end)..=start.max(end),
                        focused: end,
                    }
                }
                Request::Remove => TableRequest::Remove,
                _ => panic!("unrecognised collection request"),
            };
            rows.follow(action);
        }
        if let Some(menu) = result.menu {
            self.menu = Some(menu.key);
        }
    }
}

#[test]
fn a_flieder_cell_follows_its_object_through_sort_and_filter() {
    let mut view = View {
        desk: Desk::new(ROWS),
        state: State::new(Selection::Multiple),
        menu: None,
    };
    view.project(ROWS, Direction::Ascending);
    let mut app = test_kit::harness(Platform::Windows, view, |ui, _, view| view.show(ui));
    app.run();
    for key in [Key::Tab, Key::ArrowDown, Key::Space, Key::ArrowRight] {
        app.key_press(key);
        app.run();
    }
    assert!(app.state().desk.selected.contains(&1));
    for (count, order, position) in [
        (ROWS, Direction::Ascending, 1),
        (ROWS, Direction::Descending, ROWS - 2),
        (4, Direction::Descending, 2),
    ] {
        app.state_mut().project(count, order);
        app.run();
        let row = app.get_by_role_and_label(Role::Row, "Track 1, 10 mm");
        assert_eq!(row.accesskit_node().data().is_selected(), Some(true));
        assert_eq!(
            row.accesskit_node().data().description(),
            Some("Ausgewählt")
        );
        let cell = app.get_by_role_and_label(Role::GridCell, "10 mm");
        assert_eq!(cell.accesskit_node().data().is_selected(), Some(true));
        let name = app.get_by_role_and_label(Role::GridCell, "Track 1");
        assert!((cell.rect().width() - 3.0 * name.rect().width()).abs() < 1.0);
        assert!(cell.is_focused());
        assert_eq!(
            cell.accesskit_node().data().position_in_set(),
            Some(position)
        );
    }
    app.key_press(Key::Menu);
    app.run();
    assert_eq!(app.state().menu, Some(1));
    app.state_mut().desk.selected.clear();
    app.run();
    let row = app.get_by_role_and_label(Role::Row, "Track 1, 10 mm");
    assert_eq!(row.accesskit_node().data().description(), None);
    assert_eq!(row.accesskit_node().data().is_selected(), Some(false));
}

fn single_table(count: usize) -> egui_kittest::Harness<'static, Desk> {
    test_kit::harness(Platform::Windows, Desk::new(count), |ui, kit, rows| {
        rows.drawn.set(0);
        let current = rows.focused.map(|key| rows.row_of(key));
        let table = crate::table::Table::new("single", "Objects", &super::COLUMNS, "Selected");
        let request = table.show_single(ui, kit, rows, current, |key| {
            usize::try_from(key)
                .ok()
                .filter(|&i| i < rows.count())
                .map(|_| rows.row_of(key))
        });
        if let Some(request) = request {
            rows.follow(request);
        }
        assert!(rows.drawn.get() < 100);
    })
}

#[test]
fn single_projection_keeps_the_selected_key_and_cell_after_reordering() {
    let mut app = single_table(ROWS);
    app.run();
    for key in [Key::Tab, Key::ArrowDown, Key::Space, Key::ArrowRight] {
        app.key_press(key);
        app.run();
    }
    app.state_mut().is_reversed = true;
    app.run();
    let row = app.get_by_role_and_label(Role::Row, "Track 1, 10 mm");
    assert_eq!(row.accesskit_node().data().description(), Some("Selected"));
    assert_eq!(row.accesskit_node().data().is_selected(), Some(true));
    assert!(
        app.get_by_role_and_label(Role::GridCell, "10 mm")
            .is_focused()
    );
}

#[test]
fn click_retains_the_focused_cell_for_enter() {
    let mut app = single_table(4);
    app.run();
    app.get_by_role_and_label(Role::GridCell, "10 mm").click();
    app.run();
    assert!(
        app.get_by_role_and_label(Role::GridCell, "10 mm")
            .is_focused()
    );
    app.key_press(Key::Enter);
    app.run();
    assert_eq!(app.state().requests.last(), Some(&TableRequest::Open(1)));
}

#[test]
fn single_projection_preserves_the_active_cell_while_resizing() {
    let mut app = single_table(4);
    app.run();
    for key in [Key::Tab, Key::ArrowDown, Key::Space, Key::ArrowRight] {
        app.key_press(key);
        app.run();
    }
    let mut lost = Vec::new();
    for width in [600.0, 96.0, 600.0] {
        app.set_size(eframe::egui::vec2(width, 300.0));
        app.run();
        assert_eq!(app.state().focused, Some(1));
        assert!(app.state().selected.contains(&1));
        let length = app.get_by_role_and_label(Role::GridCell, "10 mm");
        if !length.is_focused() {
            let name = app.get_by_role_and_label(Role::GridCell, "Track 1");
            lost.push((width, name.is_focused()));
        }
    }
    app.key_press(Key::Enter);
    app.run();
    assert_eq!(app.state().requests.last(), Some(&TableRequest::Open(1)));
    assert!(
        lost.is_empty(),
        "Width and focus on name instead of length: {lost:?}"
    );
}
