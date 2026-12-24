// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Planning track with the commands of the menu "Track".

use eframe::egui::accesskit::Toggled;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_track::api::TrackPlan;
use spwk_ui_canvas::api::Tool;

use super::*;
use crate::project_desk::ProjectAccess;

/// A window whose edits are carried out.
fn editing() -> Window {
    let window = Start::default().open();
    let editor = Editor::new(Project::default());
    window.files.change(|content| content.editor = Some(editor));
    window
}

impl Window {
    fn run_track(&mut self, label: &str) {
        self.go_to_item("Track", label);
        self.press(Modifiers::NONE, Key::Enter);
    }

    fn can_run_track(&mut self, label: &str) -> bool {
        self.go_to_item("Track", label);
        let item = self.harness.query_by_role_and_label(Role::MenuItem, label);
        let item = item.unwrap_or_else(|| {
            self.harness
                .get_by_role_and_label(Role::MenuItemRadio, label)
        });
        let can_run = !item.accesskit_node().is_disabled();
        self.press(Modifiers::NONE, Key::Escape);
        self.press(Modifiers::NONE, Key::Escape);
        can_run
    }

    /// Presses a key while the plan has the focus.
    fn press_on_plan(&mut self, key: Key) {
        let plan = self
            .harness
            .get_by_role_and_label(Role::GraphicsDocument, "Plan, layer 1");
        plan.focus();
        self.harness.run();
        self.press(Modifiers::NONE, key);
    }

    /// How many pieces, connections and selected pieces there are.
    fn count(&mut self) -> [usize; 3] {
        let workbench = self.harness.state_mut();
        let selected = workbench.views.selection().objects().len();
        let track: &TrackPlan = workbench.project.state().project.track();
        [track.pieces().len(), track.connections().count(), selected]
    }
}

#[test]
fn a_small_layout_is_planned_with_the_keyboard_alone() {
    let mut window = editing();
    window.run_track("Add straight");
    assert_eq!(window.count(), [1, 0, 1]);
    for _ in 0..6 {
        window.run_track("Add curve to the left");
    }
    window.run_track("Add straight");
    assert_eq!(window.count(), [8, 7, 1]);
    for _ in 0..6 {
        window.run_track("Add curve to the left");
    }
    assert_eq!(window.count(), [14, 14, 1]);
    assert!(!window.can_run_track("Add straight"));
}

#[test]
fn new_track_without_a_selection_touches_nothing() {
    let mut window = editing();
    window.run_track("Add straight");
    window.press_on_plan(Key::Escape);
    window.run_track("Add straight");
    assert_eq!(window.count(), [2, 0, 1]);
}

#[test]
fn track_is_cut_separated_joined_and_made_one() {
    let mut window = editing();
    window.run_track("Add straight");
    assert!(!window.can_run_track("Separate"));
    assert!(!window.can_run_track("Join"));
    window.run_track("Cut in the middle");
    assert_eq!(window.count(), [2, 1, 1]);
    window.press(Modifiers::COMMAND, Key::A);
    assert!(!window.can_run_track("Cut in the middle"));
    window.run_track("Separate");
    assert_eq!(window.count(), [2, 0, 2]);
    assert!(!window.can_run_track("Make one piece"));
    window.run_track("Join");
    assert_eq!(window.count(), [2, 1, 2]);
    window.run_track("Make one piece");
    assert_eq!(window.count(), [1, 0, 1]);
}

#[test]
fn a_tool_is_shown_in_the_menu_and_put_away_with_escape() {
    let mut window = editing();
    window.run_track("Draw track");
    window.go_to_item("Track", "Draw track");
    let item = window
        .harness
        .get_by_role_and_label(Role::MenuItemRadio, "Draw track");
    assert_eq!(item.accesskit_node().toggled(), Some(Toggled::True));
    window.press(Modifiers::NONE, Key::Escape);
    window.press(Modifiers::NONE, Key::Escape);
    window.press_on_plan(Key::Escape);
    assert_eq!(window.harness.state().views.tool(), Tool::Select);
}

#[test]
fn a_plan_that_can_only_be_looked_at_gets_no_track() {
    let mut window = Start {
        project: ProjectState {
            access: ProjectAccess::ReadOnly(Vec::new()),
            ..ProjectState::default()
        },
        ..Start::default()
    }
    .open();
    for label in ["Draw track", "Cut track", "Add straight"] {
        assert!(!window.can_run_track(label), "{label}");
    }
    assert!(window.can_run_track("Select and move"));
}
