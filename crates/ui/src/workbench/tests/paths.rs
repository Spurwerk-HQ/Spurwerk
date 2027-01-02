// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Our own dialog for a file, where the platform shows none.

use std::path::PathBuf;

use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::Place;

use super::project::HOME;
use super::*;

fn open(language: &str) -> Window {
    let window = Start {
        preferences: in_language(language),
        ..Start::default()
    }
    .open();
    window
        .files
        .change(|content| content.answer = FileAnswer::Failed);
    window
}

impl Window {
    fn path(&self) -> String {
        let label = self.text("path-dialog-path");
        let field = self.harness.get_by_role_and_label(Role::TextInput, &label);
        field.accesskit_node().value().unwrap_or_default()
    }

    fn finds(&self, found: Result<Place, FileError>) {
        self.files.change(|content| content.found = Some(found));
    }

    fn looked_at(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        self.files
            .change(|content| paths.clone_from(&content.looked_at));
        paths
    }
}

#[test]
fn a_file_is_opened_by_its_path_with_the_keyboard_alone() {
    let mut window = open("en-GB");
    window.finds(Ok(Place::File));
    window.press(Modifiers::COMMAND, Key::O);
    let home = PathBuf::from(HOME);
    assert_eq!(PathBuf::from(window.path()), home);
    window.press(Modifiers::NONE, Key::End);
    let input = window.harness.input_mut();
    input.events.push(Event::Text("Harbour.spwk".to_owned()));
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.looked_at(), [home.join("Harbour.spwk")]);
    assert_eq!(window.files.requests(), ["open Harbour.spwk"]);
    assert!(!window.has_dialog());
}

#[test]
fn a_file_is_replaced_only_after_a_question() {
    let mut window = open("en-GB");
    window.finds(Ok(Place::File));
    window.press(Modifiers::COMMAND, Key::S);
    let suggested = PathBuf::from(HOME).join("Untitled.spwk");
    assert_eq!(PathBuf::from(window.path()), suggested);
    let save = window.text("path-dialog-save");
    window.click(&save);
    assert!(window.harness.query_by_role(Role::AlertDialog).is_some());
    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(PathBuf::from(window.path()), suggested);
    assert_eq!(window.files.requests(), [""; 0]);
    window.click(&save);
    let replace = window.text("path-dialog-replace");
    window.click(&replace);
    assert_eq!(window.files.requests(), ["save as Untitled.spwk"]);
}

#[test]
fn a_place_that_does_not_do_is_explained_at_the_field() {
    for (found, text) in [
        (Err(FileError::NotFound), "path-dialog-no-folder"),
        (Err(FileError::Denied), "path-dialog-denied"),
        (Ok(Place::Folder), "path-dialog-is-folder"),
    ] {
        let mut window = open("en-GB");
        window.finds(found);
        window.press(Modifiers::COMMAND, Key::S);
        let save = window.text("path-dialog-save");
        window.click(&save);
        let text = window.text(text);
        window.harness.get_by_value(&text);
        window.press(Modifiers::NONE, Key::Escape);
        assert!(!window.has_dialog());
        assert_eq!(window.files.requests(), [""; 0]);
    }
}

#[test]
fn a_disk_that_does_not_answer_can_be_left() {
    let mut window = open("en-GB");
    window.press(Modifiers::COMMAND, Key::S);
    let save = window.text("path-dialog-save");
    window
        .harness
        .get_by_role_and_label(Role::DefaultButton, &save)
        .click();
    window.harness.run_steps(3);
    assert_eq!(window.looked_at().len(), 1);
    window.harness.key_press(Key::Escape);
    window.harness.run_steps(3);
    assert!(!window.has_dialog());
}

#[test]
fn the_dialog_fits_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        let mut window = open(language);
        window.finds(Err(FileError::NotFound));
        window.press(Modifiers::COMMAND, Key::S);
        let save = window.text("path-dialog-save");
        window.click(&save);
        assert_fits(&window, language);
    }
}

#[cfg(windows)]
#[test]
fn the_dialog_looks_as_designed() {
    let mut window = open("en-GB");
    window.finds(Err(FileError::NotFound));
    window.press(Modifiers::COMMAND, Key::S);
    let save = window.text("path-dialog-save");
    window.click(&save);
    draw_alone(|| window.harness.snapshot("path-dialog"));
}
