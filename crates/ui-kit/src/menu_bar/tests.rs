// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use egui_kittest::Harness;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::ItemShortcut;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;

use super::*;
use crate::button::Button;
use crate::platform::Platform;
use crate::test_kit::focused;
use crate::test_kit::harness;

const NEW: CommandId = CommandId::new("file.new");
const SAVE: CommandId = CommandId::new("file.save");
const GRID: CommandId = CommandId::new("view.grid");
const LIGHT: CommandId = CommandId::new("view.light");

fn item(command: CommandId, label: &str, mark: ItemMark) -> MenuItem {
    MenuItem {
        command,
        label: label.to_owned(),
        shortcut: None,
        mark,
        availability: Availability::Available,
        obstacle: None,
    }
}

pub(crate) fn file_menu() -> Menu {
    menus().remove(0)
}

fn menus() -> Vec<Menu> {
    let new = MenuItem {
        shortcut: Some(ItemShortcut {
            keys: "Primary+N".parse().unwrap(),
            text: "Ctrl+N".to_owned(),
        }),
        ..item(NEW, "New", ItemMark::None)
    };
    let save = MenuItem {
        availability: Availability::Unavailable,
        obstacle: Some("Nothing has changed.".to_owned()),
        ..item(SAVE, "Save", ItemMark::None)
    };
    let grid = item(GRID, "Grid", ItemMark::Check(Marked::Yes));
    let light = item(LIGHT, "Light", ItemMark::Radio(Marked::No));
    vec![
        Menu {
            title: "File".to_owned(),
            entries: vec![
                MenuEntry::Item(new),
                MenuEntry::Separator,
                MenuEntry::Item(save),
            ],
        },
        Menu {
            title: "View".to_owned(),
            entries: vec![MenuEntry::Item(grid), MenuEntry::Item(light)],
        },
    ]
}

type Chosen = Vec<CommandId>;

fn bar() -> Harness<'static, Chosen> {
    with_menus(menus())
}

fn with_menus(menus: Vec<Menu>) -> Harness<'static, Chosen> {
    harness(
        Platform::Windows,
        Chosen::new(),
        move |ui, kit, chosen: &mut Chosen| {
            chosen
                .extend(MenuBar::new("menu", "Menu bar", &menus, "Explain", "Close").show(ui, kit));
            ui.add_space(ui.available_height() / 2.0);
            Button::new("below", "Below").show(ui, kit);
        },
    )
}

fn assert_focused(harness: &Harness<'_, Chosen>, label: &str) {
    assert_eq!(focused(harness).as_deref(), Some(label));
}

fn press(harness: &mut Harness<'_, Chosen>, key: Key) {
    harness.key_press(key);
    harness.run();
}

fn title<'tree>(harness: &'tree Harness<'_, Chosen>, name: &'tree str) -> Node<'tree> {
    harness.get_by_role_and_label(Role::MenuItem, name)
}

fn is_open(harness: &Harness<'_, Chosen>, name: &str) -> bool {
    harness
        .query_by_role(Role::Menu)
        .is_some_and(|menu| menu.accesskit_node().label().as_deref() == Some(name))
}

#[test]
fn tells_roles_names_states_and_shortcuts() {
    let mut harness = bar();
    let bar = harness.get_by_role(Role::MenuBar);
    assert_eq!(bar.accesskit_node().label().as_deref(), Some("Menu bar"));
    title(&harness, "File").click();
    harness.run();
    assert!(is_open(&harness, "File"));
    let file = title(&harness, "File");
    assert_eq!(file.accesskit_node().data().is_expanded(), Some(true));
    let new = title(&harness, "New");
    assert_eq!(
        new.accesskit_node().data().keyboard_shortcut(),
        Some("Ctrl+N")
    );
    assert!(title(&harness, "Save").accesskit_node().is_disabled());

    title(&harness, "View").hover();
    harness.run();
    assert!(is_open(&harness, "View"));
    let grid = harness.get_by_role_and_label(Role::MenuItemCheckBox, "Grid");
    assert_eq!(grid.accesskit_node().toggled(), Some(Toggled::True));
    let light = harness.get_by_role_and_label(Role::MenuItemRadio, "Light");
    assert_eq!(light.accesskit_node().toggled(), Some(Toggled::False));
}

#[test]
fn f10_leads_to_the_titles_and_back() {
    let mut harness = bar();
    press(&mut harness, Key::Tab);
    assert_focused(&harness, "File");
    press(&mut harness, Key::Tab);
    assert_focused(&harness, "Below");
    press(&mut harness, Key::F10);
    assert_focused(&harness, "File");
    press(&mut harness, Key::ArrowLeft);
    assert_focused(&harness, "View");
    press(&mut harness, Key::ArrowRight);
    assert_focused(&harness, "File");
    press(&mut harness, Key::Escape);
    assert_focused(&harness, "Below");
}

#[test]
fn arrows_move_through_a_menu_and_into_the_next() {
    let mut harness = bar();
    press(&mut harness, Key::F10);
    press(&mut harness, Key::ArrowDown);
    assert_focused(&harness, "New");
    press(&mut harness, Key::ArrowDown);
    assert_focused(&harness, "Save");
    press(&mut harness, Key::ArrowDown);
    assert_focused(&harness, "New");
    press(&mut harness, Key::ArrowRight);
    assert!(is_open(&harness, "View"));
    assert_focused(&harness, "Grid");
    press(&mut harness, Key::End);
    assert_focused(&harness, "Light");
}

#[test]
fn escape_closes_one_level() {
    let mut harness = bar();
    press(&mut harness, Key::Tab);
    assert_focused(&harness, "File");
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::F10);
    press(&mut harness, Key::Enter);
    assert_focused(&harness, "New");
    press(&mut harness, Key::Escape);
    assert!(!is_open(&harness, "File"));
    assert_focused(&harness, "File");
    press(&mut harness, Key::Escape);
    assert_focused(&harness, "Below");
    assert_eq!(harness.state().as_slice(), []);
}

#[test]
fn enter_chooses_and_the_focus_returns() {
    let mut harness = bar();
    press(&mut harness, Key::Tab);
    assert_focused(&harness, "File");
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::F10);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().as_slice(), [NEW]);
    assert!(!is_open(&harness, "File"));
    assert_focused(&harness, "Below");
}

#[test]
fn an_unavailable_item_does_nothing() {
    let mut harness = bar();
    press(&mut harness, Key::F10);
    press(&mut harness, Key::ArrowUp);
    assert_focused(&harness, "Save");
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().as_slice(), []);
    assert!(is_open(&harness, "File"));
}

fn file_menu_opened_by_pointer() -> Harness<'static, Chosen> {
    let mut harness = bar();
    title(&harness, "File").click();
    harness.run();
    assert!(is_open(&harness, "File"));
    assert_focused(&harness, "File");
    harness
}

#[test]
fn enter_on_the_title_runs_no_command() {
    let mut harness = file_menu_opened_by_pointer();
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().as_slice(), []);
}

#[test]
fn the_first_arrow_selects_a_command_after_pointer_opening() {
    let mut harness = file_menu_opened_by_pointer();
    press(&mut harness, Key::ArrowDown);
    assert_focused(&harness, "New");
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().as_slice(), [NEW]);
    assert!(!is_open(&harness, "File"));
}

#[test]
fn a_click_chooses_and_a_click_outside_closes() {
    let mut harness = bar();
    title(&harness, "View").click();
    harness.run();
    harness
        .get_by_role_and_label(Role::MenuItemCheckBox, "Grid")
        .click();
    harness.run();
    assert_eq!(harness.state().as_slice(), [GRID]);
    assert!(!is_open(&harness, "View"));

    title(&harness, "File").click();
    harness.run();
    assert!(is_open(&harness, "File"));
    harness.get_by_label("Below").click();
    harness.run();
    assert!(!is_open(&harness, "File"));

    for open in [true, false] {
        title(&harness, "File").click();
        harness.run();
        assert_eq!(is_open(&harness, "File"), open);
    }
}

#[test]
fn a_click_elsewhere_leaves_the_titles() {
    let mut harness = bar();
    press(&mut harness, Key::F10);
    harness.get_by_label("Below").click();
    harness.run();
    assert_focused(&harness, "Below");
}

fn alt(harness: &mut Harness<'_, Chosen>, between: Option<Event>) {
    let key = |pressed| Event::Key {
        key: Key::AltLeft,
        physical_key: Some(Key::AltLeft),
        pressed,
        repeat: false,
        modifiers: Modifiers {
            alt: pressed,
            ..Modifiers::NONE
        },
    };
    harness.event(key(true));
    harness.run();
    if let Some(event) = between {
        harness.event(event);
        harness.run();
    }
    harness.event(key(false));
    harness.run();
}

#[test]
fn only_alt_alone_leads_to_the_titles() {
    let mut harness = bar();
    alt(&mut harness, None);
    assert_focused(&harness, "File");
    alt(&mut harness, None);
    assert_eq!(focused(&harness), None);

    let interruptions = [
        Event::Text("x".to_owned()),
        Event::WindowFocused(false),
        Event::Key {
            key: Key::F4,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::ALT,
        },
    ];
    for event in interruptions {
        let mut harness = bar();
        alt(&mut harness, Some(event.clone()));
        assert_eq!(focused(&harness), None, "{event:?}");
    }
}

#[test]
fn an_unavailable_item_says_why() {
    let mut harness = bar();
    for key in [Key::F10, Key::ArrowDown, Key::ArrowDown] {
        press(&mut harness, key);
    }
    assert_save_reason(&harness);
}

#[test]
fn the_reason_appears_on_hover_and_is_always_described() {
    let mut harness = file_menu_opened_by_pointer();
    let save = title(&harness, "Save");
    let description = save.accesskit_node().description();
    assert_eq!(description.as_deref(), Some("Nothing has changed."));
    assert!(harness.query_by_value("Nothing has changed.").is_none());
    save.hover();
    harness.run();
    assert_save_reason(&harness);
}

fn assert_save_reason(harness: &Harness<'_, Chosen>) {
    let save = title(harness, "Save");
    let description = save.accesskit_node().description();
    assert_eq!(description.as_deref(), Some("Nothing has changed."));
    let shown = harness.get_all_by_value("Nothing has changed.");
    let labels = shown.filter(|node| node.accesskit_node().role() == Role::Label);
    assert_eq!(labels.count(), 1);
}

#[test]
fn the_explanation_returns_to_the_disabled_command() {
    let mut menus = menus();
    let MenuEntry::Item(save) = &mut menus[0].entries[2] else {
        panic!("Save command expected");
    };
    save.obstacle = Some("Nothing has changed. ".repeat(120));
    let mut harness = with_menus(menus);
    harness.set_size(vec2(400.0, 300.0));
    for key in [Key::F10, Key::ArrowUp, Key::F1] {
        press(&mut harness, key);
    }
    let area = harness.get_by_role_and_label(Role::ScrollView, "Save");
    assert!(area.accesskit_node().is_focused());
    press(&mut harness, Key::End);
    let area = harness.get_by_role_and_label(Role::ScrollView, "Save");
    assert!(
        area.accesskit_node()
            .data()
            .scroll_y()
            .is_some_and(|y| y > 0.0)
    );
    press(&mut harness, Key::Escape);
    assert_focused(&harness, "Save");
    assert!(is_open(&harness, "File"));
    assert_eq!(harness.state().as_slice(), []);
    press(&mut harness, Key::ArrowDown);
    assert_focused(&harness, "New");
}
