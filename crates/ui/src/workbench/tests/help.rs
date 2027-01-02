// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening the user guide and the links of notes.

use super::*;
use spwk_shared_kernel::api::WebAddress;

use crate::browser::GuideTopic;
use crate::browser::PageFailure;

/// The page of the guide about `topic`.
pub(super) fn guide(topic: GuideTopic, language: &str) -> Page {
    let language = language.to_owned();
    Page::Guide { topic, language }
}

fn opened(window: &Window) -> Vec<Page> {
    window.opened.borrow().clone()
}

#[test]
fn f1_opens_the_chapter_for_what_is_on_the_screen() {
    let mut window = Start {
        preferences: in_language("de-DE"),
        notices: vec!["A problem".to_owned()],
        ..Start::default()
    }
    .open();
    window.press(Modifiers::NONE, Key::F1);
    window.press(Modifiers::NONE, Key::Escape);
    window.press(Modifiers::NONE, Key::F1);
    window.go_to_item("Datei", "Einstellungen");
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    window.press(Modifiers::NONE, Key::F1);
    let topics = [
        GuideTopic::Data,
        GuideTopic::Workbench,
        GuideTopic::Settings,
    ];
    assert_eq!(opened(&window), topics.map(|topic| guide(topic, "de-DE")));
    assert!(window.has_dialog());
}

#[test]
fn macos_leaves_f1_to_the_user() {
    let mut window = Start {
        platform: Platform::MacOs,
        ..Start::default()
    }
    .open();
    window.press(Modifiers::NONE, Key::F1);
    assert_eq!(opened(&window), []);
}

#[test]
fn the_help_menu_opens_the_guide() {
    let mut window = Start::default().open();
    window.press(Modifiers::NONE, Key::F10);
    window.press(Modifiers::NONE, Key::ArrowLeft);
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Enter);
    let expected = guide(GuideTopic::Workbench, "en-GB");
    assert_eq!(opened(&window), [expected]);
}

#[test]
fn a_field_that_waits_for_keys_gets_f1_first() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.open_settings("settings-shortcuts");
    let plan = window
        .harness
        .get_all_by_label_contains("Plan")
        .find(|node| node.accesskit_node().role() == Role::Button)
        .and_then(|node| node.accesskit_node().label())
        .unwrap();
    window.tab_to(&plan);
    window.press(Modifiers::NONE, Key::Enter);
    window.press(Modifiers::NONE, Key::F1);
    assert_eq!(opened(&window), []);
}

#[test]
fn a_failure_says_what_the_user_can_do() {
    let place = "C:\\Spurwerk\\guide\\en-GB\\help-settings.html";
    let web = WebAddress::parse("https://example.org/signal").unwrap();
    for (failure, expected, title) in [
        (PageFailure::NoGuide, "missing", "command-guide"),
        (
            PageFailure::GuideNotOpened(place.to_owned()),
            place,
            "command-guide",
        ),
        (
            PageFailure::WebNotOpened(web),
            "https://example.org/signal",
            "command-open-link",
        ),
    ] {
        let mut window = Start {
            platform: Platform::Linux,
            page: PageState::Failed(failure),
            ..Start::default()
        }
        .open();
        window.press(Modifiers::COMMAND, Key::Comma);
        window.press(Modifiers::NONE, Key::F1);
        let dialogs = window.harness.query_all_by_role(Role::Dialog);
        assert_eq!(dialogs.count(), 2);
        let texts = window.harness.query_all_by_role(Role::Label);
        let texts: Vec<_> = texts
            .filter_map(|node| node.accesskit_node().value())
            .collect();
        assert!(
            texts.iter().any(|text| text.contains(expected)),
            "{texts:?}"
        );
        window.press(Modifiers::NONE, Key::Escape);
        let title = window.text(title);
        let failed = window.harness.query_by_role_and_label(Role::Dialog, &title);
        assert!(failed.is_none());
        assert!(window.has_dialog());
    }
}

#[test]
fn f1_opens_the_place_for_the_panel_that_the_user_works_in() {
    for (workspace, panel, topic) in [
        (Key::Num1, "panel-catalogue", GuideTopic::Placing),
        (Key::Num1, "panel-findings", GuideTopic::Findings),
        (Key::Num1, "panel-layers", GuideTopic::Layers),
        (Key::Num1, "panel-inspector", GuideTopic::Values),
        (Key::Num1, "panel-objects", GuideTopic::Objects),
        (Key::Num3, "panel-parts", GuideTopic::Parts),
    ] {
        let mut window = Start::default().open();
        window.press(Modifiers::COMMAND, workspace);
        let title = window.text(panel);
        window.click_on(Role::Tab, &title);
        window.press(Modifiers::NONE, Key::F1);
        assert_eq!(opened(&window), [guide(topic, "en-GB")], "{panel}");
    }
}

#[test]
fn f1_opens_the_place_for_the_dialog() {
    for (command, topic) in [
        ("command-export", GuideTopic::Export),
        ("command-data-sets", GuideTopic::Imports),
        ("command-versions", GuideTopic::Versions),
        ("command-project-settings", GuideTopic::ProjectSettings),
        ("command-packs", GuideTopic::Packs),
    ] {
        let mut window = Start::default().open();
        let (menu, command) = (window.text("menu-file"), window.text(command));
        window.go_to_item(&menu, &command);
        window.press(Modifiers::NONE, Key::Enter);
        assert!(window.has_dialog(), "{command}");
        window.press(Modifiers::NONE, Key::F1);
        assert_eq!(opened(&window), [guide(topic, "en-GB")], "{command}");
    }
}

#[test]
fn the_menu_explanation_takes_f1_before_the_guide() {
    let mut window = Start {
        project: plan::two_straights(),
        look: Some(PlatformLook {
            text_scale: spwk_ports_platform::api::TextScale::new(3.0),
            ..PlatformLook::default()
        }),
        size: smallest(2.0),
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::A);
    window.go_to_item("Track", "Easement…");
    let item = window
        .harness
        .get_by_role_and_label(Role::MenuItem, "Easement…");
    assert!(item.accesskit_node().is_disabled());
    let explanation = item.accesskit_node().description();
    let helps = window
        .harness
        .query_all_by_role_and_label(Role::Button, "Show explanation");
    assert!(
        helps
            .into_iter()
            .any(|button| button.accesskit_node().description().as_deref() == Some("Easement…")),
        "{explanation:?}"
    );
    window.press(Modifiers::NONE, Key::F1);
    assert_eq!(opened(&window), []);
    assert!(
        window
            .harness
            .get_by_role_and_label(Role::ScrollView, "Easement…")
            .is_focused()
    );
    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(window.focused().as_deref(), Some("Easement…"));
}
