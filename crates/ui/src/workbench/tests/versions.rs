// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Earlier versions, what is left after a crash, and the settings for both.

use std::sync::Arc;
use std::time::Duration;
use std::time::SystemTime;

use super::*;
use crate::autosave::AutosaveInterval;
use crate::autosave::AutosaveSwitch;
use crate::project_desk::KeptVersion;
use crate::project_desk::VersionKey;

fn version(number: u64, minutes: u64) -> KeptVersion {
    KeptVersion {
        key: VersionKey { project: 1, number },
        name: Some("Harbour".to_owned()),
        time: SystemTime::now() - Duration::from_mins(minutes),
        is_unsaved: number == 2,
    }
}

fn open(project: ProjectState) -> Window {
    Start {
        project,
        ..Start::default()
    }
    .open()
}

fn after_a_crash() -> ProjectState {
    ProjectState {
        versions: Arc::new([version(2, 5), version(1, 125)]),
        left_unsaved: Some(version(2, 5)),
        ..ProjectState::default()
    }
}

fn is_asking(window: &Window) -> bool {
    window.harness.query_by_role(Role::AlertDialog).is_some()
}

#[test]
fn what_is_left_after_a_crash_is_offered_once() {
    let mut window = open(after_a_crash());
    assert!(is_asking(&window));
    let text = window.harness.query_by_label_contains("5 minutes ago");
    assert!(text.is_some());
    window.press(Modifiers::NONE, Key::Escape);
    window.harness.run();
    assert!(!is_asking(&window));
    assert_eq!(window.files.requests(), Vec::<String>::new());

    for (button, request) in [
        ("recovery-open", "open version 2"),
        ("project-unsaved-discard", "give up version 2"),
    ] {
        let mut window = open(after_a_crash());
        let button = window.text(button);
        window.tab_to(&button);
        window.press(Modifiers::NONE, Key::Enter);
        window.harness.run();
        assert!(!is_asking(&window));
        assert_eq!(window.files.requests(), [request]);
    }
}

#[test]
fn the_keyboard_alone_opens_an_earlier_version() {
    let mut window = open(ProjectState {
        left_unsaved: None,
        ..after_a_crash()
    });
    let command = window.text("command-versions");
    window.go_to_item("File", &command);
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    window.tab_to("Harbour");
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Space);
    let button = window.text("versions-open");
    window.tab_to(&button);
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.run();
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), ["open version 1"]);
}

#[test]
fn without_versions_the_dialog_says_when_there_are_some() {
    let mut window = open(ProjectState::default());
    let command = window.text("command-versions");
    window.go_to_item("File", &command);
    window.press(Modifiers::NONE, Key::Enter);
    let empty = window.text("versions-empty");
    assert!(window.harness.query_by_label(&empty).is_some());
    let button = window.text("versions-open");
    assert!(window.harness.query_by_label(&button).is_none());
}

#[test]
fn the_settings_say_what_no_versions_mean() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.open_settings("settings-saving");
    let interval = window.text("settings-autosave-interval");
    window.tab_to(&interval);
    window.press(Modifiers::NONE, Key::Enter);
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Enter);
    let chosen = window.harness.state().preferences.autosave.interval;
    assert_eq!(Some(chosen), AutosaveInterval::from_minutes(20));

    let switch = window.text("settings-autosave");
    window.tab_to(&switch);
    window.press(Modifiers::NONE, Key::Space);
    let autosave = window.harness.state().preferences.autosave;
    assert_eq!(autosave.switch, AutosaveSwitch::Off);
    let warning = window.text("settings-autosave-off");
    let shown = window.harness.query_all_by_label_contains(&warning);
    assert!(shown.count() > 0);
    assert_eq!(window.files.requests().len(), 2);
}

/// Compares both dialogs with reference images, as the tests of `ui-kit` do.
#[cfg(windows)]
#[test]
fn versions_look() {
    let mut window = Start {
        platform: Platform::Linux,
        preferences: in_language("de-DE"),
        project: after_a_crash(),
        ..Start::default()
    }
    .open();
    draw_alone(|| window.harness.snapshot("versions-recovery"));
    window.press(Modifiers::NONE, Key::Escape);
    let command = window.text("command-versions");
    window.go_to_item("Datei", &command);
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.run();
    draw_alone(|| window.harness.snapshot("versions-list"));
}
