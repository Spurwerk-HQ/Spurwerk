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

use super::*;
use crate::button::Button;
use crate::platform::Platform;
use crate::test_kit;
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
            obstacle: None,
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
    group_with(test_kit::kit(Platform::Windows), titles)
}

fn group_with(kit: Kit, titles: &'static [&'static str]) -> Harness<'static, Seen> {
    let menu = menu();
    test_kit::harness_with(kit, Seen::default(), move |ui, kit, seen| {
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
fn narrow_headers_keep_touch_targets_and_keyboard_focus() {
    let mut harness = group_with(test_kit::touch_kit(), &["Objects", "Findings", "Layers"]);
    harness.set_size(vec2(160.0, 300.0));
    harness.run();
    tab(&harness, "Objects").focus();
    harness.run();
    for title in ["Findings", "Layers"] {
        harness.key_press(Key::ArrowRight);
        harness.run();
        let current = tab(&harness, title);
        assert!(current.is_focused());
        let target = current.rect();
        let menu = harness
            .get_by_role_and_label(Role::Button, "Panel menu")
            .rect();
        assert!(
            target.width() >= 48.0 && target.height() >= 48.0,
            "{target:?}"
        );
        assert!(
            harness.ctx.content_rect().contains_rect(target)
                && target.right() + 12.0 <= menu.left() + 0.5,
            "{target:?} beside {menu:?}"
        );
    }
}

#[test]
fn the_first_tab_settles_at_a_fractional_panel_edge() {
    let panels = [PanelTab::new("objects", "Objects")];
    let menu = menu();
    let mut harness = harness(Platform::Windows, (), move |ui, kit, ()| {
        let mut clip = ui.max_rect();
        clip.min.x += 0.25;
        ui.shrink_clip_rect(clip);
        PanelGroup::new("Panels", &panels, 0, &menu).show(ui, kit, |_| {});
    });
    harness.get_by_role(Role::Tab).focus();
    harness.run();
    assert!(harness.get_by_role(Role::Tab).is_focused());
}

#[test]
fn narrowing_a_panel_keeps_the_focused_tab_in_view() {
    let mut harness = group(&["Objects", "Findings", "Layers"]);
    tab(&harness, "Objects").focus();
    harness.run();
    press(&mut harness, Key::End);
    let initial = tab(&harness, "Layers");
    assert!(initial.is_focused());
    let before = initial.rect();
    harness.set_size(vec2(160.0, 300.0));
    harness.run();
    let current = tab(&harness, "Layers");
    assert!(current.is_focused());
    let content = harness.ctx.content_rect();
    assert!(!content.contains_rect(before));
    assert!(content.contains_rect(current.rect()));
}

#[test]
fn four_titles_and_menu_keep_their_targets() {
    let titles = &["Objects", "Findings", "Layers", "Inspector"];
    for width in [95.0, 96.0, 107.0, 108.0, 160.0] {
        let mut harness = group_with(test_kit::touch_kit(), titles);
        harness.set_size(vec2(width + 16.0, 300.0));
        harness.run();
        tab(&harness, "Objects").focus();
        harness.run();
        for name in &titles[1..] {
            press(&mut harness, Key::ArrowRight);
            let target = tab(&harness, name);
            let menu = harness
                .get_by_role_and_label(Role::Button, "Panel menu")
                .rect();
            let bounds = target.rect();
            assert!(target.is_focused());
            assert!(bounds.width() >= 48.0 && bounds.height() >= 48.0);
            assert!(menu.width() >= 48.0 && menu.height() >= 48.0);
            assert!(harness.ctx.content_rect().contains_rect(bounds));
            assert!(harness.ctx.content_rect().contains_rect(menu));
            let gap = 12.0;
            if width < 108.0 {
                assert!(
                    bounds.bottom() + gap <= menu.top(),
                    "{width}: {bounds:?} {menu:?}"
                );
            } else {
                assert!(
                    bounds.right() + gap <= menu.left(),
                    "{width}: {bounds:?} {menu:?}"
                );
            }
        }
        press(&mut harness, Key::Tab);
        assert!(
            harness
                .get_by_role_and_label(Role::Button, "Panel menu")
                .is_focused()
        );
    }
}

#[test]
fn short_touch_panel_reveals_both_the_menu_and_the_first_field() {
    let mut harness = group_with(
        test_kit::touch_kit(),
        &["Objects", "Findings", "Layers", "Inspector"],
    );
    let mut clipped = Vec::new();
    for width in [95.0, 96.0, 107.0, 108.0] {
        let size = vec2(width, 96.0);
        harness.set_size(size + vec2(16.0, 16.0));
        harness.run();
        tab(&harness, "Objects").focus();
        harness.run();
        let panel = harness.ctx.content_rect().shrink(8.0);
        press(&mut harness, Key::Tab);
        let menu = harness.get_by_role_and_label(Role::Button, "Panel menu");
        assert!(menu.is_focused());
        if !panel.contains_rect(menu.rect()) || menu.rect().height() < 48.0 {
            clipped.push((width, "menu"));
        }
        press(&mut harness, Key::Tab);
        let field = harness.get_by_role_and_label(Role::Button, "Inside");
        assert!(field.is_focused());
        if !panel.contains_rect(field.rect()) || field.rect().height() < 48.0 {
            clipped.push((width, "field"));
        }
        for role in [Role::Button, Role::Tab] {
            harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
            harness.run();
            let title = if role == Role::Button {
                "Panel menu"
            } else {
                "Objects"
            };
            let target = harness.get_by_role_and_label(role, title);
            assert!(target.is_focused());
            assert!(panel.contains_rect(target.rect()));
        }
    }
    assert!(clipped.is_empty(), "Clipped targets: {clipped:?}");
}
