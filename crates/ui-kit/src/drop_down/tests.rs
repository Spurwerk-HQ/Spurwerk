// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::HasPopup;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::test_kit::PLATFORMS;
use crate::test_kit::harness;

const LABEL: &str = "Article";
const OPTIONS: [&str; 5] = ["24611 left", "24612 right", "Buffer", "Crossing", "Curve"];

fn list_of_articles(platform: Platform) -> Harness<'static, usize> {
    harness(platform, 1, |ui, kit, selected| {
        if let Some(index) = DropDown::new("article", LABEL, &OPTIONS).show(ui, kit, *selected) {
            *selected = index;
        }
        ui.label("Below");
    })
}

fn field<'tree>(harness: &'tree Harness<'_, usize>) -> Node<'tree> {
    harness.get_by_role_and_label(Role::ComboBox, LABEL)
}

fn is_open(harness: &Harness<'_, usize>) -> bool {
    harness.query_by_role(Role::ListBox).is_some()
}

/// The labels of the options that have the focus or are selected.
fn current(harness: &Harness<'_, usize>) -> (Vec<String>, Vec<String>) {
    let mut focused = Vec::new();
    let mut selected = Vec::new();
    for option in harness.get_all_by_role(Role::ListBoxOption) {
        let node = option.accesskit_node();
        let label = node.label().unwrap();
        if node.is_focused() {
            focused.push(label.clone());
        }
        if node.is_selected() == Some(true) {
            selected.push(label);
        }
    }
    (focused, selected)
}

fn assert_current(harness: &Harness<'_, usize>, label: &str) {
    let expected = vec![label.to_owned()];
    assert_eq!(current(harness), (expected.clone(), expected));
}

fn opened_by_keys(platform: Platform) -> Harness<'static, usize> {
    let mut harness = list_of_articles(platform);
    field(&harness).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    harness
}

#[test]
fn tells_its_name_choice_and_state() {
    let mut harness = list_of_articles(Platform::Windows);
    let node = field(&harness);
    let node = node.accesskit_node();
    assert_eq!(node.value().as_deref(), Some("24612 right"));
    assert_eq!(node.data().is_expanded(), Some(false));
    assert_eq!(node.has_popup(), Some(HasPopup::Listbox));

    field(&harness).click();
    harness.run();
    assert_eq!(
        field(&harness).accesskit_node().data().is_expanded(),
        Some(true)
    );
    let list = harness.get_by_role(Role::ListBox);
    assert_eq!(list.accesskit_node().label().as_deref(), Some(LABEL));
}

#[test]
fn the_list_is_as_wide_as_the_field() {
    let mut harness = list_of_articles(Platform::Windows);
    field(&harness).click();
    harness.run();
    let list = harness.get_by_role(Role::ListBox).rect();
    let field = field(&harness).rect();
    let frame = 2.0 * (list.left() - field.left());
    assert_eq!(list.width() + frame, field.width());
}

#[test]
fn every_opening_key_leads_to_the_current_choice() {
    let keys = [
        (Modifiers::NONE, Key::Space),
        (Modifiers::NONE, Key::Enter),
        (Modifiers::ALT, Key::ArrowDown),
    ];
    for (modifiers, key) in keys {
        let mut harness = list_of_articles(Platform::Windows);
        field(&harness).focus();
        harness.run();
        harness.key_press_modifiers(modifiers, key);
        harness.run();
        assert!(is_open(&harness), "{key:?}");
        assert_current(&harness, "24612 right");
    }
}

#[test]
fn the_selected_state_follows_the_focus() {
    let mut harness = opened_by_keys(Platform::Windows);
    let steps = [
        (Key::ArrowDown, "Buffer"),
        (Key::ArrowUp, "24612 right"),
        (Key::End, "Curve"),
        (Key::ArrowDown, "24611 left"),
        (Key::Home, "24611 left"),
        (Key::ArrowUp, "Curve"),
    ];
    for (key, label) in steps {
        harness.key_press(key);
        harness.run();
        assert_current(&harness, label);
    }
}

#[test]
fn two_quick_arrows_move_two_options() {
    let mut harness = opened_by_keys(Platform::Windows);
    for _ in 0..2 {
        harness.key_press(Key::ArrowDown);
        harness.step();
    }
    harness.run();
    assert_current(&harness, "Crossing");
}

#[test]
fn typing_jumps_to_a_match() {
    let mut harness = opened_by_keys(Platform::Windows);
    harness.event(Event::Text("c".to_owned()));
    harness.run();
    assert_current(&harness, "Crossing");
    harness.event(Event::Text("u".to_owned()));
    harness.run();
    assert_current(&harness, "Curve");
}

#[test]
fn enter_chooses_and_returns_to_the_field() {
    let mut harness = opened_by_keys(Platform::Windows);
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), 2);
    assert!(!is_open(&harness));
    assert!(field(&harness).is_focused());
}

#[test]
fn escape_and_tab_close_without_a_change() {
    for key in [Key::Escape, Key::Tab] {
        let mut harness = opened_by_keys(Platform::Windows);
        harness.key_press(Key::ArrowDown);
        harness.run();
        harness.key_press(key);
        harness.run();
        assert_eq!(*harness.state(), 1, "{key:?}");
        assert!(!is_open(&harness), "{key:?}");
        assert!(field(&harness).is_focused(), "{key:?}");
    }
}

#[test]
fn a_click_chooses_and_a_click_outside_closes() {
    let mut harness = list_of_articles(Platform::Windows);
    field(&harness).click();
    harness.run();
    harness
        .get_by_role_and_label(Role::ListBoxOption, "Curve")
        .click();
    harness.run();
    assert_eq!(*harness.state(), 4);
    assert!(!is_open(&harness));

    field(&harness).click();
    harness.run();
    assert!(is_open(&harness));
    let corner = harness.ctx.content_rect().max - vec2(1.0, 1.0);
    harness.drag_at(corner);
    harness.run();
    assert!(is_open(&harness));
    harness.drop_at(corner);
    harness.run();
    assert!(!is_open(&harness));
    assert_eq!(*harness.state(), 4);
}

#[test]
fn only_linux_holds_the_choice_in_a_child() {
    for platform in PLATFORMS {
        let mut harness = list_of_articles(platform);
        let children: Vec<String> = harness
            .query_all_by_role(Role::MenuListOption)
            .filter_map(|child| child.accesskit_node().label())
            .collect();
        let expected: &[&str] = match platform {
            Platform::Linux => &["24612 right"],
            Platform::Windows | Platform::MacOs => &[],
        };
        assert_eq!(children, expected, "{platform:?}");

        field(&harness).click();
        harness.run();
        let open = harness.query_all_by_role(Role::MenuListOption).count();
        assert_eq!(open, 0, "{platform:?}");
    }
}

#[test]
fn cancelling_a_mixed_choice_keeps_the_placeholder_out_of_the_list() {
    let mut list = harness(Platform::Windows, OPTIONS.len(), |ui, kit, selected| {
        let field = DropDown::new("article", LABEL, &OPTIONS)
            .label_place(LabelPlace::Beside)
            .no_choice("Mixed");
        if let Some(next) = field.show(ui, kit, *selected) {
            *selected = next;
        }
    });
    field(&list).focus();
    list.run();
    list.key_press(Key::Enter);
    list.run();
    assert!(is_open(&list));
    assert_eq!(
        list.get_all_by_role(Role::ListBoxOption).count(),
        OPTIONS.len()
    );
    assert!(
        list.query_by_role_and_label(Role::ListBoxOption, "Mixed")
            .is_none()
    );
    list.key_press(Key::Escape);
    list.run();
    assert_eq!(*list.state(), OPTIONS.len());
    assert!(!is_open(&list));
}
