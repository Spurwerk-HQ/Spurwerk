// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menus in the window.

use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::TextScale;

use super::plan::open;
use super::plan::two_straights;
use super::*;
use crate::collection_desk::CollectionAccess;
use crate::collection_desk::CollectionFault;
use crate::docking::full_screen::ScreenState;
use crate::menu_reach::MenuReach;
use crate::menus;
use crate::menus::ItemContext;
use crate::menus::ItemShortcuts;
use crate::project_desk::ProjectAccess;
use crate::situation::Abilities;
use crate::situation::Ability;
use crate::situation::Surroundings;

#[test]
fn every_menu_item_can_be_reached_in_the_smallest_window() {
    for (scale, text) in [(2.0, 1.0), (1.0, 3.0)] {
        let look = PlatformLook {
            text_scale: TextScale::new(text),
            ..PlatformLook::default()
        };
        let window = Start {
            preferences: in_language("de-DE"),
            size: smallest(scale),
            look: Some(look),
            ..Start::default()
        };
        let mut window = window.open();
        let content = window.harness.ctx.content_rect();
        window.press(Modifiers::NONE, Key::F10);
        for menu in menus::contents(&Command::all(&Workspace::ALL)) {
            window.press(Modifiers::NONE, Key::ArrowDown);
            for _ in menu.1.iter().flatten() {
                let item = window.harness.get_by(is_focused);
                let place = item.rect();
                let is_seen = content.contains_rect(place);
                assert!(is_seen, "{item:?} at {place:?} in {content:?}");
                window.press(Modifiers::NONE, Key::ArrowDown);
            }
            window.press(Modifiers::NONE, Key::Escape);
            window.press(Modifiers::NONE, Key::ArrowRight);
        }
    }
}

/// Opens the context menu of a straight, in the plan or in the list of objects.
fn open_menu(window: &mut Window, role: Role) {
    let straight = window.harness.get_by_role_and_label(role, "Straight 2");
    straight.click_secondary();
    window.harness.run();
}

/// The items of the open context menu.
fn items(window: &Window) -> Vec<String> {
    let menu = window.text("context-menu");
    let menu = window.harness.get_by_role_and_label(Role::Menu, &menu);
    let items = menu.children_recursive();
    let items = items.filter_map(|item| item.accesskit_node().label());
    items.collect()
}

#[test]
fn the_plan_and_the_list_of_objects_have_the_same_context_menu() {
    let mut offered = Vec::new();
    for role in [Role::GraphicsObject, Role::GridCell] {
        let mut window = open(two_straights());
        open_menu(&mut window, role);
        assert_eq!(window.selected_pieces(), 1, "{role:?}");
        offered.push(items(&window));
        assert!(items(&window).len() <= 15, "{role:?}");
        window
            .harness
            .get_by_role_and_label(Role::MenuItem, "Delete")
            .click();
        window.harness.run();
        let requests = window.files.requests();
        let last = requests.last().unwrap();
        assert!(last.starts_with("Edit Remove"), "{role:?}: {last}");
        let menu = window.text("context-menu");
        assert!(window.harness.query_by_label(&menu).is_none());
    }
    let [plan, list] = offered.as_slice() else {
        panic!("{offered:?}");
    };
    assert_eq!(plan, list);
    for expected in [
        "Cut",
        "Delete",
        "Cut in the middle",
        "Add straight",
        "Select connected track",
    ] {
        assert!(
            plan.iter().any(|item| item.starts_with(expected)),
            "{plan:?}"
        );
    }
    assert!(
        !plan.iter().any(|item| item.starts_with("Join")),
        "{plan:?}"
    );
}

#[test]
fn the_context_menu_of_a_plan_that_can_only_be_looked_at_changes_nothing() {
    for role in [Role::GraphicsObject, Role::GridCell] {
        let mut window = open(ProjectState {
            access: ProjectAccess::ReadOnly(Vec::new()),
            ..two_straights()
        });
        open_menu(&mut window, role);
        let delete = window
            .harness
            .get_by_role_and_label(Role::MenuItem, "Delete");
        assert!(delete.accesskit_node().is_disabled(), "{role:?}");
        window.harness.get_by_role_and_label(Role::MenuItem, "Copy");
    }
}

#[test]
fn a_shortcut_closes_the_context_menu() {
    let mut window = open(two_straights());
    open_menu(&mut window, Role::GraphicsObject);
    window.press(Modifiers::COMMAND, Key::Num3);
    window.press(Modifiers::COMMAND, Key::Num1);
    let menu = window.text("context-menu");
    assert!(window.harness.query_by_label(&menu).is_none());
}

#[test]
fn a_menu_scrolls_only_when_the_window_is_too_low() {
    for (height, is_whole) in [(1000.0, true), (400.0, false)] {
        let window = Start {
            project: two_straights(),
            size: Vec2::new(1000.0, height),
            ..Start::default()
        };
        let mut window = window.open();
        window.press(Modifiers::COMMAND, Key::A);
        window
            .harness
            .get_by_role_and_label(Role::GridCell, "Straight 2")
            .scroll_to_me();
        window.harness.run();
        open_menu(&mut window, Role::GridCell);
        let menu = window.text("context-menu");
        let menu = window.harness.get_by_role_and_label(Role::Menu, &menu);
        let place = menu.rect();
        let mut items = menu.children_recursive();
        let is_seen = items.all(|item| {
            let role = item.accesskit_node().role();
            role != Role::MenuItem || place.contains_rect(item.rect())
        });
        assert_eq!(is_seen, is_whole, "{height}: {place:?}");
    }
}

/// The items of all menus that cannot start now, with the reasons that they give.
fn obstacles(window: &mut Window) -> Vec<(String, Option<String>)> {
    let workbench = window.harness.state_mut();
    let state = workbench.project.state();
    let surroundings = Surroundings {
        shown: workbench.shown,
        screen: ScreenState::Normal,
        clipboard: &workbench.clipboard,
        abilities: Abilities {
            export: Ability::Missing,
            layout_import: Ability::Missing,
            list_import: Ability::Missing,
            vehicle_import: Ability::Given,
        },
    };
    let context = ItemContext {
        translator: &workbench.translator,
        platform: Platform::Windows,
        shortcuts: ItemShortcuts::Hidden,
        state: workbench.views.situation(state, surroundings),
        reach: MenuReach::Everything,
    };
    let menus = menus::describe(&workbench.key_map, context);
    let entries = menus.into_iter().flat_map(|menu| menu.entries);
    let items = entries.filter_map(|entry| match entry {
        MenuEntry::Item(item) => Some(item),
        MenuEntry::Separator | MenuEntry::Platform(_) | _ => None,
    });
    let closed = items.filter(|item| item.availability == Availability::Unavailable);
    closed.map(|item| (item.label, item.obstacle)).collect()
}

/// The reason that the item `label` gives.
fn obstacle(window: &mut Window, label: &str) -> Option<String> {
    let found = obstacles(window).into_iter();
    found
        .filter(|(item, _)| item == label)
        .find_map(|(_, why)| why)
}

#[test]
fn every_unavailable_command_says_why() {
    let read_only = ProjectAccess::ReadOnly(Vec::new());
    for access in [ProjectAccess::Editable, read_only] {
        for project in [two_straights(), ProjectState::default()] {
            let mut window = open(ProjectState {
                access: access.clone(),
                ..project
            });
            for keys in [None, Some(Key::A), Some(Key::Num3)] {
                if let Some(key) = keys {
                    window.press(Modifiers::COMMAND, key);
                }
                let obstacles = obstacles(&mut window);
                assert_ne!(obstacles, []);
                for (label, why) in obstacles {
                    assert!(why.is_some(), "{label} after {keys:?}, {access:?}");
                }
            }
        }
    }
}

#[test]
fn an_unavailable_command_names_what_stands_in_its_way_first() {
    let mut window = open(two_straights());
    let expect = |window: &mut Window, label: &str, id: &'static str| {
        let expected = window.text(id);
        assert_eq!(obstacle(window, label), Some(expected), "{label}");
    };
    expect(&mut window, "Delete", "obstacle-nothing-selected");
    expect(&mut window, "Paste", "obstacle-nothing-copied");
    window.press(Modifiers::COMMAND, Key::A);
    expect(&mut window, "Cut in the middle", "obstacle-needs-one-way");
    expect(&mut window, "Unlock", "obstacle-none-locked");
    window.press(Modifiers::COMMAND, Key::Num3);
    expect(&mut window, "Delete", "obstacle-other-workspace");
    let mut window = open(ProjectState {
        access: ProjectAccess::ReadOnly(Vec::new()),
        ..two_straights()
    });
    expect(&mut window, "Delete", "obstacle-read-only");
    expect(&mut window, "Copy", "obstacle-nothing-selected");
}

#[test]
fn a_command_of_a_collection_that_cannot_be_changed_says_so() {
    let mut project = two_straights();
    project.collection.access = CollectionAccess::ReadOnly(CollectionFault::Damaged);
    let mut window = open(project);
    for label in ["Save Collection", "Import vehicles…"] {
        let expected = window.text("obstacle-collection-read-only");
        assert_eq!(obstacle(&mut window, label), Some(expected), "{label}");
    }
}

/// Compares pictures; only Windows machines of the CI have a graphics adapter.
#[cfg(windows)]
#[test]
fn the_context_menu_looks_like_its_reference() {
    let window = Start {
        project: two_straights(),
        preferences: in_language("de-DE"),
        size: Vec2::new(1280.0, 800.0),
        ..Start::default()
    };
    let mut window = window.open();
    window.press(Modifiers::COMMAND, Key::A);
    window.press(Modifiers::NONE, Key::Escape);
    let straight = window.harness.get_all_by_role(Role::GraphicsObject);
    straight.last().unwrap().click_secondary();
    window.harness.run();
    draw_alone(|| window.harness.snapshot("context-menu"));
}
