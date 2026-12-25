// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The line below the plan and what empty views offer.

use super::plan::open;
use super::plan::two_straights;
use super::*;
use crate::project_desk::ProjectAccess;

/// The name of the tool that the line below the plan shows.
fn tool(window: &Window) -> Option<String> {
    let lines = window.harness.query_all_by_role(Role::Status);
    let mut names = lines.filter_map(|line| {
        let line = line.accesskit_node();
        line.description().and(line.label())
    });
    names.next()
}

#[test]
fn the_line_below_the_plan_names_the_tool_and_ends_it() {
    let mut window = open(two_straights());
    let select = window.text("command-tool-select");
    let end = window.text("tool-end");
    assert_eq!(tool(&window), Some(select.clone()));
    assert!(window.harness.query_by_label(&end).is_none());
    for (menu, item) in [
        ("menu-track", "command-tool-draw"),
        ("menu-track", "command-tool-cut"),
        ("menu-drawing", "command-tool-ruler"),
    ] {
        let (menu, item) = (window.text(menu), window.text(item));
        window.go_to_item(&menu, &item);
        window.press(Modifiers::NONE, Key::Enter);
        assert_eq!(tool(&window), Some(item));
        window.click(&end);
        assert_eq!(tool(&window), Some(select.clone()));
    }
}

#[test]
fn the_empty_plan_leads_to_the_catalogue() {
    let mut window = open(ProjectState::default());
    let action = window.text("plan-empty-catalogue");
    window.click(&action);
    let panel = window.text("panel-catalogue");
    let tab = window.harness.get_by_role_and_label(Role::Tab, &panel);
    assert_eq!(tab.accesskit_node().is_selected(), Some(true));

    for project in [
        two_straights(),
        ProjectState {
            access: ProjectAccess::ReadOnly(Vec::new()),
            ..ProjectState::default()
        },
    ] {
        let window = open(project);
        assert!(window.harness.query_by_label(&action).is_none());
    }
}

/// Compares pictures; only Windows machines of the CI have a graphics adapter.
#[cfg(windows)]
#[test]
fn the_empty_plan_looks_as_designed() {
    let window = Start {
        preferences: in_language("de-DE"),
        size: smallest(1.0),
        ..Start::default()
    };
    draw_alone(|| window.open().harness.snapshot("empty-plan"));
}

#[test]
fn the_empty_parts_list_leads_to_the_plan() {
    let mut window = open(ProjectState::default());
    window.press(Modifiers::COMMAND, Key::Num3);
    let action = window.text("parts-show-plan");
    window.click(&action);
    let plan = window.text("workspace-plan");
    let tab = window.harness.get_by_role_and_label(Role::Tab, &plan);
    assert_eq!(tab.accesskit_node().is_selected(), Some(true));
}
