// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;

use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuBarError;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_ports_platform::api::MenuReport;

use super::*;

#[derive(Clone, Default)]
struct FakeMenuBar {
    menus: Rc<RefCell<Vec<Menu>>>,
    report: Rc<RefCell<Option<MenuReport>>>,
    refusal: Option<MenuBarError>,
}

impl Debug for FakeMenuBar {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FakeMenuBar")
            .finish_non_exhaustive()
    }
}

impl NativeMenuBar for FakeMenuBar {
    fn install(&mut self, _commands: Vec<CommandId>, report: MenuReport) {
        *self.report.borrow_mut() = Some(report);
    }

    fn show(&mut self, menus: &[Menu]) -> Result<(), MenuBarError> {
        *self.menus.borrow_mut() = menus.to_vec();
        self.refusal.clone().map_or(Ok(()), Err)
    }
}

impl FakeMenuBar {
    fn open(&self, language: &str) -> Window {
        Start {
            platform: Platform::MacOs,
            preferences: in_language(language),
            menu_bar: Some(Box::new(self.clone())),
            project: catalogue::with_articles(),
            size: Vec2::new(1200.0, 800.0),
            ..Start::default()
        }
        .open()
    }

    fn choose(&self, window: &mut Window, command: &'static str) {
        (self.report.borrow().as_ref().unwrap())(CommandId::new(command));
        window.harness.run();
    }

    fn titles(&self) -> Vec<String> {
        let menus = self.menus.borrow();
        menus.iter().map(|menu| menu.title.clone()).collect()
    }

    fn item(&self, command: &'static str) -> MenuItem {
        let menus = self.menus.borrow();
        let mut entries = menus.iter().flat_map(|menu| &menu.entries);
        let item = entries.find_map(|entry| {
            let MenuEntry::Item(item) = entry else {
                return None;
            };
            (item.command == CommandId::new(command)).then_some(item)
        });
        item.unwrap().clone()
    }
}

#[test]
fn the_menu_bar_of_the_platform_takes_the_place_of_the_one_in_the_window() {
    let bar = FakeMenuBar::default();
    let window = bar.open("de-DE");
    assert!(window.harness.query_by_role(Role::MenuBar).is_none());
    let expected = [
        "Spurwerk",
        "Datei",
        "Bearbeiten",
        "Gleis",
        "Zeichnung",
        "Ansicht",
        "Hilfe",
    ];
    assert_eq!(bar.titles(), expected);
}

#[test]
fn a_shortcut_of_the_menus_works_through_the_menus_alone() {
    let bar = FakeMenuBar::default();
    let mut window = bar.open("en-GB");
    assert_eq!(bar.item("workspace-build").shortcut.unwrap().text, "⌘3");
    window.press(Modifiers::COMMAND, Key::Num3);
    assert_eq!(window.shown_panel().as_deref(), Some("Plan"));
    bar.choose(&mut window, "workspace-build");
    assert_eq!(window.shown_panel().as_deref(), Some("Build"));
    assert_eq!(
        bar.item("workspace-build").mark,
        ItemMark::Radio(Marked::Yes)
    );
}

#[test]
fn a_text_gets_the_keys_for_editing_text() {
    let bar = FakeMenuBar::default();
    let mut window = bar.open("en-GB");
    let copies = |bar: &FakeMenuBar| bar.item("copy").shortcut.is_some();
    assert!(copies(&bar));
    let title = window.text("panel-catalogue");
    window.click_on(Role::Tab, &title);
    window.search("s2");
    assert!(!copies(&bar));
    assert!(bar.item("workspace-build").shortcut.is_some());
    window.press(Modifiers::NONE, Key::ArrowDown);
    assert!(copies(&bar));
}

#[test]
fn a_dialog_gets_the_keys_and_leaves_only_help_and_quitting() {
    let bar = FakeMenuBar::default();
    let mut window = bar.open("en-GB");
    bar.choose(&mut window, "settings");
    assert!(window.has_dialog());
    for (command, availability) in [
        ("new", Availability::Unavailable),
        ("settings", Availability::Unavailable),
        ("workspace-build", Availability::Unavailable),
        ("guide", Availability::Available),
        ("quit", Availability::Available),
    ] {
        let item = bar.item(command);
        assert_eq!(item.availability, availability, "{command}");
        assert_eq!(item.shortcut, None, "{command}");
    }
    bar.choose(&mut window, "workspace-build");
    bar.choose(&mut window, "guide");
    assert_eq!(window.opened.borrow().len(), 1);
    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(window.shown_panel().as_deref(), Some("Plan"));
    assert_eq!(bar.item("new").availability, Availability::Available);
}

#[test]
fn menus_that_the_platform_refuses_come_into_the_window() {
    let bar = FakeMenuBar {
        refusal: Some(MenuBarError::new("no")),
        ..FakeMenuBar::default()
    };
    let mut window = bar.open("en-GB");
    assert!(window.has_dialog());
    window.press(Modifiers::NONE, Key::Escape);
    assert!(window.harness.query_by_role(Role::MenuBar).is_some());
    window.press(Modifiers::COMMAND, Key::Num3);
    assert_eq!(window.shown_panel().as_deref(), Some("Build"));
}
