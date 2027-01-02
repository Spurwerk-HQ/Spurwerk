// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::PointerButton;
use eframe::egui::Pos2;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_theme::api::MIN_PANEL_LENGTH;

use super::*;
use crate::button::Button;
use crate::platform::Platform;
use crate::test_kit::focused;
use crate::test_kit::harness;

const FLOAT: CommandId = CommandId::new("float");

/// What the group reported since the start.
#[derive(Default)]
struct Seen {
    active: usize,
    dragged: Option<usize>,
    command: Option<CommandId>,
    entered: bool,
}

fn menu() -> Menu {
    let item = |command, label: &str| {
        MenuEntry::Item(MenuItem {
            command,
            label: label.to_owned(),
            shortcut: None,
            mark: ItemMark::None,
            availability: Availability::Available,
        })
    };
    Menu {
        title: "Panel menu".to_owned(),
        entries: vec![
            item(CommandId::new("move"), "Move to…"),
            item(FLOAT, "Float"),
        ],
    }
}

fn group(titles: &'static [&'static str]) -> Harness<'static, Seen> {
    let menu = menu();
    harness(Platform::Windows, Seen::default(), move |ui, kit, seen| {
        let tabs: Vec<_> = titles
            .iter()
            .map(|title| PanelTab::new(title, title))
            .collect();
        let group = PanelGroup::new("Panels", &tabs, seen.active, &menu);
        let input = group.show(ui, kit, |ui| {
            Button::new("inside", "Inside").show(ui, kit);
        });
        seen.active = input.selected.unwrap_or(seen.active);
        seen.dragged = input.dragged.or(seen.dragged);
        seen.command = input.command.or(seen.command);
        seen.entered |= input.entered;
    })
}

fn tab<'tree>(harness: &'tree Harness<'_, Seen>, title: &'tree str) -> Node<'tree> {
    harness.get_by_role_and_label(Role::Tab, title)
}

fn press(harness: &mut Harness<'_, Seen>, key: Key) {
    harness.key_press(key);
    harness.run();
}

/// Presses the pointer at `place` and holds it.
fn hold(harness: &mut Harness<'_, Seen>, place: Pos2) {
    harness.event(Event::PointerMoved(place));
    harness.event(Event::PointerButton {
        pos: place,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    harness.run();
}

#[test]
fn is_a_group_named_by_the_panel_in_front() {
    let mut harness = group(&["Objects", "Inspector"]);
    harness.get_by_role_and_label(Role::Group, "Objects");
    harness.get_by_role_and_label(Role::TabList, "Panels");
    harness.get_by_role_and_label(Role::Button, "Panel menu");
    tab(&harness, "Inspector").click();
    harness.run();
    harness.get_by_role_and_label(Role::Group, "Inspector");
    assert_eq!(
        tab(&harness, "Inspector").accesskit_node().is_selected(),
        Some(true)
    );
}

#[test]
fn the_keyboard_reaches_the_title_the_menu_and_the_content() {
    let mut harness = group(&["Objects", "Inspector"]);
    for expected in ["Objects", "Panel menu", "Inside"] {
        press(&mut harness, Key::Tab);
        assert_eq!(focused(&harness).as_deref(), Some(expected));
    }
    assert!(harness.state().entered);
}

#[test]
fn the_menu_opens_and_answers_by_keyboard() {
    let mut harness = group(&["Objects"]);
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::Tab);
    for opening in [Key::Enter, Key::Space, Key::ArrowDown] {
        press(&mut harness, opening);
        assert_eq!(
            focused(&harness).as_deref(),
            Some("Move to…"),
            "{opening:?}"
        );
        press(&mut harness, Key::Escape);
        assert!(harness.query_by_role(Role::Menu).is_none(), "{opening:?}");
        assert_eq!(focused(&harness).as_deref(), Some("Panel menu"));
    }
    press(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().command, Some(FLOAT));
    assert!(harness.query_by_role(Role::Menu).is_none());
}

#[test]
fn the_menu_answers_to_the_pointer() {
    let mut harness = group(&["Objects"]);
    harness.get_by_label("Panel menu").click();
    harness.run();
    harness
        .get_by_role_and_label(Role::MenuItem, "Float")
        .click();
    harness.run();
    assert_eq!(harness.state().command, Some(FLOAT));
}

#[test]
fn a_title_can_be_dragged_without_coming_to_the_front() {
    let mut harness = group(&["Objects", "Inspector"]);
    let start = tab(&harness, "Inspector").rect().center();
    hold(&mut harness, start);
    harness.event(Event::PointerMoved(start + vec2(40.0, 40.0)));
    harness.run();
    assert_eq!(harness.state().dragged, Some(1));
    assert_eq!(harness.state().active, 0);
}

#[test]
fn a_press_on_empty_space_enters_the_panel() {
    let mut harness = group(&["Objects"]);
    assert!(!harness.state().entered);
    let corner = harness.ctx.content_rect().center();
    hold(&mut harness, corner);
    assert!(harness.state().entered);
}

#[test]
fn narrowing_the_panel_keeps_the_focused_title_in_view() {
    let mut harness = group(&["Throttles", "Accessories", "Feedback"]);
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::End);
    harness.set_size(vec2(MIN_PANEL_LENGTH.get(), 300.0));
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Feedback"));
    let target = tab(&harness, "Feedback").rect();
    assert!(
        harness.ctx.content_rect().contains_rect(target),
        "{target:?}"
    );
}

#[test]
fn the_keyboard_reveals_each_title_and_the_menu_in_a_narrow_header() {
    let mut harness = group(&["Throttles", "Accessories", "Feedback"]);
    harness.set_size(vec2(MIN_PANEL_LENGTH.get(), 300.0));
    harness.run();
    for (key, role, title) in [
        (Key::Tab, Role::Tab, "Throttles"),
        (Key::ArrowRight, Role::Tab, "Accessories"),
        (Key::End, Role::Tab, "Feedback"),
        (Key::Tab, Role::Button, "Panel menu"),
    ] {
        press(&mut harness, key);
        assert_eq!(focused(&harness).as_deref(), Some(title));
        let target = harness.get_by_role_and_label(role, title).rect();
        assert!(
            harness.ctx.content_rect().contains_rect(target),
            "{title}: {target:?}"
        );
    }
}

#[test]
fn every_title_can_be_clicked_in_the_narrowest_panel() {
    let mut harness = group(&["Throttles", "Accessories", "Feedback"]);
    harness.set_size(vec2(MIN_PANEL_LENGTH.get(), 300.0));
    harness.run();
    let menu = harness.get_by_role_and_label(Role::Button, "Panel menu");
    let menu = menu.rect();
    let kit = crate::test_kit::kit(Platform::Windows);
    let target = kit.length(LengthToken::SizeTargetMin);
    let gap = kit.length(LengthToken::Space2);
    let viewport = harness.get_by_role(Role::TabList).rect();
    assert!(viewport.right() + gap <= menu.left() + 0.5);
    assert!(menu.width() >= target && menu.height() >= target);
    for (index, title) in ["Throttles", "Accessories", "Feedback"].iter().enumerate() {
        tab(&harness, title).scroll_to_me();
        harness.run();
        let visible = tab(&harness, title).rect();
        assert!(visible.width() >= target && visible.height() >= target);
        assert!(viewport.expand(0.5).contains_rect(visible));
        let target = tab(&harness, title);
        assert!(
            harness.ctx.content_rect().contains_rect(target.rect()),
            "{title}: {:?}",
            target.rect()
        );
        target.click();
        harness.run();
        assert_eq!(harness.state().active, index);
    }
}

#[test]
fn fixed_menu_is_outside_the_visible_tabs() {
    let labels = ["Throttles", "Accessories", "Feedback"];
    let mut harness = group(&["Throttles", "Accessories", "Feedback"]);
    let kit = crate::test_kit::kit(Platform::Windows);
    let minimum = kit.length(LengthToken::SizeTargetMin);
    let gap = kit.length(LengthToken::Space2);
    for width in [96.0, 80.0] {
        harness.set_size(vec2(width + 16.0, 300.0));
        harness.run();
        let menu = harness
            .get_by_role_and_label(Role::Button, "Panel menu")
            .rect();
        let visible = harness.get_by_role(Role::TabList).rect();
        assert!(visible.right() + gap <= menu.left() + 0.5);
        for (index, label) in labels.iter().enumerate() {
            tab(&harness, label).scroll_to_me();
            harness.run();
            let target = tab(&harness, label);
            let area = target.rect();
            assert!(area.width() >= minimum && area.height() >= minimum);
            assert!(visible.expand(0.5).contains_rect(area));
            assert_eq!(
                harness
                    .get_by_role_and_label(Role::Button, "Panel menu")
                    .rect(),
                menu
            );
            target.click();
            harness.run();
            assert_eq!(harness.state().active, index);
        }
    }
}
