// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan in its panel and the commands for it.

use std::sync::Arc;

use eframe::egui::accesskit::Toggled;
use spwk_geometry::api::Curve;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_ui_canvas::api::Wheel;

use super::*;
use crate::browser::GuideTopic;
use crate::project_desk::Changes;
use crate::project_desk::OpenedProject;
use crate::project_desk::ProjectAccess;

/// A Project with two straights.
pub(super) fn two_straights() -> ProjectState {
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let straight = |y: f64| Curve::between((0.0, y).into(), (100.0, y).into()).unwrap();
    let curves = vec![straight(0.0), straight(100.0)];
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

pub(super) fn open(project: ProjectState) -> Window {
    Start {
        project,
        ..Start::default()
    }
    .open()
}

impl Window {
    pub(super) fn selected_pieces(&self) -> usize {
        self.harness.state().views.selection().objects().len()
    }

    pub(super) fn is_item_enabled(&mut self, menu: &str, label: &str) -> bool {
        self.go_to_item(menu, label);
        let item = self.harness.get_by_role_and_label(Role::MenuItem, label);
        let is_enabled = !item.accesskit_node().is_disabled();
        self.press(Modifiers::NONE, Key::Escape);
        self.press(Modifiers::NONE, Key::Escape);
        is_enabled
    }
}

#[test]
fn everything_is_selected_and_deleted() {
    let mut window = open(two_straights());
    assert!(!window.is_item_enabled("Edit", "Delete"));
    window.press(Modifiers::COMMAND, Key::A);
    assert_eq!(window.selected_pieces(), 2);
    window.go_to_item("Edit", "Delete");
    window.press(Modifiers::NONE, Key::Enter);
    let requests = window.files.requests();
    let [request] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(request.starts_with("Edit Remove"), "{request}");
}

#[test]
fn nothing_is_deleted_from_a_plan_that_can_only_be_looked_at() {
    let mut window = open(ProjectState {
        access: ProjectAccess::ReadOnly(Vec::new()),
        ..two_straights()
    });
    window.press(Modifiers::COMMAND, Key::A);
    assert_eq!(window.selected_pieces(), 2);
    assert!(!window.is_item_enabled("Edit", "Delete"));
    assert!(!window.is_item_enabled("Edit", "Lock"));
}

#[test]
fn another_project_starts_without_a_selection() {
    let mut window = open(two_straights());
    window.press(Modifiers::COMMAND, Key::A);
    window.files.change(|content| content.state.opening += 1);
    window.harness.run();
    assert_eq!(window.selected_pieces(), 0);
}

#[test]
fn the_user_comes_back_to_the_selection_of_each_project() {
    let project = |opening| OpenedProject {
        opening,
        file: None,
        name: None,
        changes: Changes::None,
    };
    let mut state = two_straights();
    state.open = [project(0), project(1)].into();
    let mut window = open(state);
    window.press(Modifiers::COMMAND, Key::A);
    for (opening, count) in [(1, 0), (0, 2)] {
        window
            .files
            .change(|content| content.state.opening = opening);
        window.harness.run();
        assert_eq!(window.selected_pieces(), count);
    }
}

#[test]
fn the_plan_commands_belong_to_the_workspace_with_the_plan() {
    let mut window = open(two_straights());
    assert!(window.is_item_enabled("View", "Zoom in"));
    window.press(Modifiers::COMMAND, Key::Num3);
    assert!(!window.is_item_enabled("View", "Zoom in"));
    window.press(Modifiers::COMMAND, Key::A);
    assert_eq!(window.selected_pieces(), 0);
}

#[test]
fn enter_on_a_piece_leads_to_the_inspector() {
    let mut window = open(two_straights());
    window
        .harness
        .get_by_role_and_label(Role::GraphicsObject, "Straight 2")
        .focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    let inspector = window.text("panel-inspector");
    assert_eq!(window.focused(), Some(inspector));
}

#[test]
fn the_wheel_is_set_in_the_settings() {
    let window = Start {
        platform: Platform::Linux,
        ..Start::default()
    };
    let mut window = window.open();
    window.press(Modifiers::COMMAND, Key::Comma);
    let label = window.text("settings-wheel");
    window.tab_to(&label);
    window.press(Modifiers::NONE, Key::Space);
    let saved = window.saved.borrow();
    assert_eq!(saved.last().unwrap().wheel, Wheel::Zooms);
}

#[test]
fn f1_on_the_plan_opens_its_chapter() {
    let mut window = open(two_straights());
    window
        .harness
        .get_by_role_and_label(Role::GraphicsObject, "Straight 2")
        .focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::F1);
    let topics = window.opened.borrow().clone();
    assert_eq!(topics, [help::guide(GuideTopic::Plan, "en-GB")]);
}

#[test]
fn the_list_shares_the_selection_with_the_plan() {
    let mut window = open(two_straights());
    let cell = |window: &Window| {
        let cells = window
            .harness
            .get_all_by_role_and_label(Role::GridCell, "Straight 2");
        cells.count()
    };
    assert_eq!(cell(&window), 1);
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "Straight 2")
        .click();
    window.harness.run();
    assert_eq!(window.selected_pieces(), 1);
    window.press(Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(window.selected_pieces(), 2);
    window.press(Modifiers::NONE, Key::Delete);
    let requests = window.files.requests();
    assert!(requests.last().unwrap().starts_with("Edit Remove"));
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.focused(), Some(window.text("panel-inspector")));
}

#[test]
fn a_click_on_a_title_turns_the_order_round() {
    let mut window = open(two_straights());
    let top = |window: &Window, name: &str| {
        let cell = window.harness.get_by_role_and_label(Role::GridCell, name);
        cell.rect().top()
    };
    assert!(top(&window, "Straight 2") < top(&window, "Straight 3"));
    let title = |window: &Window, label: &str| {
        let cell = window
            .harness
            .get_by_role_and_label(Role::ColumnHeader, label);
        cell.click();
    };
    title(&window, "Name, sorted ascending");
    window.harness.run();
    assert!(top(&window, "Straight 2") > top(&window, "Straight 3"));
    title(&window, "Name, sorted descending");
}

#[test]
fn an_empty_plan_says_so_in_the_list() {
    let window = open(ProjectState::default());
    let text = window.text("objects-empty");
    window.harness.get_by_label(&text);
}

#[test]
fn a_joint_is_insulated_in_the_inspector() {
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let straight = |x: f64| Curve::between((x, 0.0).into(), (x + 100.0, 0.0).into()).unwrap();
    let curves = vec![straight(0.0), straight(100.0)];
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    let mut window = open(ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    });
    window.click_on(Role::GridCell, "Straight 2");
    assert!(window.harness.query_by_label("End 1").is_none());
    window
        .harness
        .get_by_role_and_label(Role::ComboBox, "End 2")
        .focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    window
        .harness
        .get_by_role_and_label(Role::ListBoxOption, "Left rail insulated")
        .click_accesskit();
    window.harness.run();
    let requests = window.files.requests();
    let edit = requests.last().unwrap();
    assert!(
        edit.starts_with("Edit Insulate") && edit.ends_with("Left)"),
        "{edit}"
    );
}

#[test]
fn a_length_is_typed_in_the_inspector() {
    let mut window = open(two_straights());
    window.press(Modifiers::COMMAND, Key::A);
    let total = window
        .harness
        .get_by_role_and_label(Role::SpinButton, "Total length");
    assert_eq!(total.accesskit_node().value().as_deref(), Some("200 mm"));
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "Straight 2")
        .click();
    window.harness.run();
    let field = window
        .harness
        .get_by_role_and_label(Role::SpinButton, "Length");
    assert_eq!(field.accesskit_node().value().as_deref(), Some("100 mm"));
    field.focus();
    window.harness.run();
    window.press(Modifiers::COMMAND, Key::A);
    assert_eq!(window.selected_pieces(), 1);
    window
        .harness
        .get_by_role_and_label(Role::SpinButton, "Length")
        .type_text("3 in");
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    let requests = window.files.requests();
    let [request] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(request.starts_with("Edit Reshape"), "{request}");
}

#[test]
fn the_inspector_turns_a_piece_about_its_start() {
    let mut window = open(two_straights());
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "Straight 3")
        .click();
    window.harness.run();
    window
        .harness
        .get_by_role_and_label(Role::SpinButton, "Direction")
        .focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::PageUp);
    let requests = window.files.requests();
    let [request] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(request.starts_with("Edit Move"), "{request}");
}

#[test]
fn a_locked_piece_can_only_be_unlocked() {
    let mut project = two_straights();
    let mut editor = Editor::new(Project::clone(&project.project));
    let pieces = editor.project().track().pieces().map(|piece| piece.id);
    let pieces = pieces.take(1).collect();
    let is_locked = true;
    editor
        .execute(Edit::SetLocked { pieces, is_locked })
        .unwrap();
    project.project = Arc::new(editor.project().clone());
    let mut window = open(project);
    window.press(Modifiers::COMMAND, Key::A);
    let lock = window
        .harness
        .get_by_role_and_label(Role::CheckBox, "Locked");
    assert_eq!(lock.accesskit_node().toggled(), Some(Toggled::Mixed));
    let layer = window
        .harness
        .get_by_role_and_label(Role::ComboBox, "Layer");
    assert!(layer.accesskit_node().is_disabled());
}
