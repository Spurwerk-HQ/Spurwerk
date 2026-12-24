// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan in its panel and the commands for it.

use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_ui_canvas::api::Wheel;

use super::*;
use crate::project_desk::ProjectAccess;

/// A Project with two straights.
fn two_straights() -> ProjectState {
    let mut editor = Editor::unsaved(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let straight = |y: f64| Curve::between((0.0, y).into(), (100.0, y).into()).unwrap();
    let curves = vec![straight(0.0), straight(100.0)];
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

fn open(project: ProjectState) -> Window {
    Start {
        project,
        ..Start::default()
    }
    .open()
}

impl Window {
    fn selected_pieces(&self) -> usize {
        self.harness.state().views.selection().objects().len()
    }

    fn is_item_enabled(&mut self, menu: &str, label: &str) -> bool {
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
    window.harness.get_by_label("Straight 2").focus();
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
    window.harness.get_by_label("Straight 2").focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::F1);
    let topics = window.opened.borrow().clone();
    assert_eq!(topics, [(GuideTopic::Plan, "en-GB".to_owned())]);
}
