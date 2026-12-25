// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog with the settings of the Project.

use std::sync::Arc;

use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use super::*;
use crate::project_desk::ProjectAccess;

/// The state of a Project in H0 with a smallest radius of 360 mm.
fn metre_gauge() -> ProjectState {
    let mut editor = Editor::new(Project::default());
    let settings = editor.project().settings().clone();
    let settings = settings.with_scale(Scale::new(87.0));
    let settings = settings.with_gauge(Some(Length::from_millimetres(12.0)));
    let minimum = Some(Length::from_millimetres(360.0));
    let settings = settings.unwrap().with_minimum_radius(minimum).unwrap();
    editor.execute(Edit::ChangeSettings(settings)).unwrap();
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

/// The window with the dialog over it.
fn open(project: ProjectState, language: &str) -> Window {
    let mut window = Start {
        project,
        preferences: in_language(language),
        ..Start::default()
    }
    .open();
    let (menu, command) = (window.text("menu-file"), "command-project-settings");
    let command = window.text(command);
    window.go_to_item(&menu, &command);
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    window
}

impl Window {
    pub(super) fn value(&self, role: Role, label: &str) -> Option<String> {
        let node = self.harness.get_by_role_and_label(role, label);
        node.accesskit_node().value()
    }

    /// The one edit that was asked for.
    fn edit(&self) -> String {
        let requests = self.files.requests();
        let [request] = requests.as_slice() else {
            panic!("{requests:?}");
        };
        request.clone()
    }
}

#[test]
fn a_size_brings_its_scale_and_gauge() {
    let mut window = open(ProjectState::default(), "en-GB");
    assert_eq!(
        window.value(Role::ComboBox, "Size").as_deref(),
        Some("Not set")
    );
    window
        .harness
        .get_by_role_and_label(Role::ComboBox, "Size")
        .focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    window
        .harness
        .get_by_role_and_label(Role::ListBoxOption, "N")
        .click_accesskit();
    window.harness.run();
    let edit = window.edit();
    assert!(edit.contains("Scale(160.0)"), "{edit}");
    assert!(edit.contains("gauge: Some(Length(9.0))"), "{edit}");
}

#[test]
fn the_fields_show_what_is_set() {
    let window = open(metre_gauge(), "de-DE");
    let value = |role, label| window.value(role, label);
    assert_eq!(value(Role::ComboBox, "Nenngröße").as_deref(), Some("H0"));
    assert_eq!(
        value(Role::ComboBox, "Strecke").as_deref(),
        Some("H0m, Meterspur (NEM 010)")
    );
    let origin = "NEM 010, Ausgabe 2011, gelesen am 24.12.2026.";
    assert_eq!(
        window.harness.query_all_by_label_contains(origin).count(),
        1
    );
    assert_eq!(value(Role::SpinButton, "Maßstab 1:").as_deref(), Some("87"));
    assert_eq!(
        value(Role::SpinButton, "Mindestradius").as_deref(),
        Some("360 mm")
    );
}

#[test]
fn a_scale_names_the_gauges_of_both_standards() {
    let mut editor = Editor::new(Project::default());
    let settings = editor.project().settings().clone();
    let settings = settings.with_scale(Scale::new(160.0));
    let gauge = Some(Length::from_millimetres(9.0));
    let settings = settings.with_gauge(gauge).unwrap();
    editor.execute(Edit::ChangeSettings(settings)).unwrap();
    let project = ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    };
    let mut window = open(project, "en-GB");
    let shown = window.value(Role::ComboBox, "Line");
    assert_eq!(shown.as_deref(), Some("N, standard gauge (NEM 010)"));
    window.pick_text("Line", "N, standard gauge (NMRA S-3.2)");
    assert!(window.edit().contains("gauge: Some(Length(9.017"));
}

#[test]
fn the_radius_is_limited_with_a_box() {
    let mut window = open(ProjectState::default(), "en-GB");
    let field = "Smallest radius";
    assert!(window.harness.query_by_label(field).is_none());
    window
        .harness
        .get_by_role_and_label(Role::CheckBox, "Limit the radius of curves")
        .click_accesskit();
    window.harness.run();
    assert!(window.edit().contains("minimum_radius: Some"));
}

#[test]
fn the_largest_gap_of_a_joint_is_typed() {
    let mut window = open(ProjectState::default(), "en-GB");
    window.enter_number("Largest gap", "0.8");
    let edit = window.edit();
    assert!(edit.contains("gap: Length(0.8)"), "{edit}");
}

#[test]
fn a_project_that_can_only_be_looked_at_keeps_its_settings() {
    let project = ProjectState {
        access: ProjectAccess::ReadOnly(Vec::new()),
        ..metre_gauge()
    };
    let window = open(project, "en-GB");
    for (role, label) in [
        (Role::ComboBox, "Size"),
        (Role::ComboBox, "Line"),
        (Role::CheckBox, "Limit the radius of curves"),
    ] {
        let node = window.harness.get_by_role_and_label(role, label);
        assert!(node.accesskit_node().is_disabled(), "{label}");
    }
    let gauge = window
        .harness
        .get_by_role_and_label(Role::SpinButton, "Gauge");
    assert!(gauge.accesskit_node().is_read_only());
}

#[cfg(windows)]
#[test]
fn project_settings_look() {
    let mut window = open(metre_gauge(), "de-DE");
    draw_alone(|| window.harness.snapshot("project-settings"));
}
