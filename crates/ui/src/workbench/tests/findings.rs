// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The findings of the checks in their panel and on the plan.

use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::PlanCheck;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;

use super::*;

/// The text of the gap in English.
const GAP: &str = "Gap of 2\u{a0}mm";

/// The window with two straights 2 mm apart and what the checks find in them.
pub(super) fn open_with_gap(preferences: Preferences) -> Window {
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let straight = |from: f64| Curve::between((from, 0.0).into(), (from + 98.0, 0.0).into());
    let curves = vec![straight(0.0).unwrap(), straight(100.0).unwrap()];
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    let project = Arc::new(editor.project().clone());
    let check = PlanCheck::new(vec![Box::new(LooseEnds)]);
    let project = ProjectState {
        findings: check.findings(&project, &|| false).unwrap().into(),
        project,
        ..ProjectState::default()
    };
    Start {
        project,
        preferences,
        size: Vec2::new(1200.0, 800.0),
        ..Start::default()
    }
    .open()
}

impl Window {
    pub(super) fn click_on(&mut self, role: Role, label: &str) {
        self.harness
            .get_by_role_and_label(role, label)
            .scroll_to_me();
        self.harness.run();
        self.harness.get_by_role_and_label(role, label).click();
        self.harness.run();
    }

    fn selected(&self) -> usize {
        self.harness.state().views.selection().objects().len()
    }
}

#[test]
fn a_finding_in_the_list_selects_its_pieces_and_leads_to_the_plan() {
    let mut window = open_with_gap(in_language("en-GB"));
    window.click_on(Role::Tab, "Findings");
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "Warning");
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "Straight 2 and Straight 3");
    window.click_on(Role::GridCell, GAP);
    assert_eq!(window.selected(), 2);
    assert_eq!(window.focused().as_deref(), Some(GAP));
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.focused().as_deref(), Some("Track plan"));
}

#[test]
fn a_marker_on_the_plan_leads_to_the_list() {
    let mut window = open_with_gap(in_language("de-DE"));
    let marker = "Warnung: Lücke von 2\u{a0}mm, Gerade 2 und Gerade 3";
    window
        .harness
        .get_by_role_and_label(Role::GraphicsSymbol, marker)
        .click_accesskit();
    window.harness.run();
    assert_eq!(window.selected(), 2);
    assert_eq!(window.focused().as_deref(), Some("Befunde"));
}

#[test]
fn a_plan_without_faults_says_so() {
    let mut window = Start::default().open();
    let text = window.text("findings-empty");
    window.click_on(Role::Tab, "Findings");
    window.harness.get_by_label(&text);
}

#[cfg(windows)]
#[test]
fn findings_look() {
    let mut window = open_with_gap(in_language("en-GB"));
    window.click_on(Role::Tab, "Findings");
    window.click_on(Role::GridCell, GAP);
    draw_alone(|| window.harness.snapshot("findings"));
}
