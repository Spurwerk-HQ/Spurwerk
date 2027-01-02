// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A list of parts from a file beside that of the plan.

use spwk_ports_interchange::api::Separator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;

use super::*;
use crate::browser::GuideTopic;
use crate::catalogue_desk::ImportFailure;
use crate::list_desk::ListPurpose;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;

/// A list with an article of the plan, an unknown one, a repeated one and an unreadable row.
fn list() -> ProjectMessage {
    let lines: [&[&str]; 6] = [
        &["Brand", "Number", "Quantity", "Name"],
        &["Example", "G1", "1", "Straight"],
        &["Example", "X9", "4", "Station"],
        &["Example", "F9", "1", ""],
        &["Example", "X9", "1", ""],
        &["Example", "S5", "some", ""],
    ];
    prices::preview(ListPurpose::Parts, Separator::Semicolon, &lines)
}

fn open(language: &str, size: Vec2) -> Window {
    Start {
        project: parts::mixed_track(),
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open()
}

impl Window {
    fn import_parts(&mut self, message: ProjectMessage) {
        let file = FileLocation::new("/shop/prices.csv".into());
        self.files
            .change(|content| content.answer = FileAnswer::Chosen(file));
        let (menu, command) = (self.text("menu-file"), self.text("command-import-parts"));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
        self.tell(message);
    }

    fn open_list(&mut self) {
        self.import_parts(list());
        self.harness.get_by_role(Role::DefaultButton).click();
        self.harness.run();
        assert!(!self.has_dialog());
    }
}

#[test]
fn the_keyboard_alone_opens_a_list_after_a_preview_and_changes_nothing() {
    let mut window = open("en-GB", smallest(1.0));
    window.import_parts(list());
    for text in [
        "The articles of 2 rows are in the Catalogue or in the plan.",
        "The article of 1 row is unknown.",
        "1 row names an article again.",
        "1 row cannot be read",
        "No whole quantity (line 6)",
        "Added to line 3",
    ] {
        assert!(window.shows(text), "{text}");
    }
    window.tab_to("Open list with 3 articles");
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.run();
    assert!(!window.has_dialog());
    assert!(window.shows("From prices.csv, not from the plan"));
    let read = "read Parts in prices.csv with None";
    assert_eq!(window.files.requests(), [read]);
}

#[test]
fn the_opened_list_stands_beside_that_of_the_plan() {
    let mut window = open("en-GB", Vec2::new(1100.0, 700.0));
    window.open_list();
    let cells = window.cells();
    for row in [
        &["2", "Track G1", "G1", "Example"][..],
        &["1", "Straight", "G1", "Example"],
        &["5", "Station", "X9", "Example"],
        &["1", "Track F9", "F9", "Example"],
    ] {
        assert!(cells.windows(row.len()).any(|one| one == row), "{cells:?}");
    }
    window.pick("parts-file-view", "parts-file-view-comparison");
    let cells = window.cells();
    for row in [
        ["Track G1", "Example G1", "2", "1", "1 missing"],
        ["Track F9", "Example F9", "1", "1", "As needed"],
        ["Station", "Example X9", "0", "5", "5 left over"],
    ] {
        assert!(cells.windows(row.len()).any(|one| one == row), "{cells:?}");
    }
    assert!(window.shows("2 parts of the plan have no article number"));
    window.enter_on("parts-file-close");
    assert!(window.shows("Import a CSV file with articles and quantities."));
}

#[test]
fn what_was_recognised_can_be_corrected() {
    let mut window = open("en-GB", Vec2::new(1100.0, 700.0));
    let lines: [&[&str]; 2] = [&["S1", "x", "2"], &["S2", "y", "3"]];
    window.import_parts(prices::preview(
        ListPurpose::Parts,
        Separator::Semicolon,
        &lines,
    ));
    assert!(window.shows("Say which columns hold the number and the quantity"));
    window.enter("Brand of all articles", "Example");
    window.pick_text("Number", "1: S1");
    window.pick_text("Quantity", "3: 2");
    window.pick_text("Name of the part", "2: x");
    window.tab_to("Open list with 2 articles");
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.run();
    let cells = window.cells();
    let row = ["3", "y", "S2", "Example"];
    assert!(cells.windows(row.len()).any(|one| one == row), "{cells:?}");
}

#[test]
fn a_list_can_be_exported_only_while_it_is_open() {
    let mut window = Start {
        project: parts::mixed_track(),
        exporters: exports::exporters(),
        size: Vec2::new(1100.0, 700.0),
        ..Start::default()
    }
    .open();
    let contents = |window: &mut Window| {
        window.press(Modifiers::COMMAND, Key::Num3);
        let (menu, command) = (window.text("menu-file"), window.text("command-export"));
        window.go_to_item(&menu, &command);
        window.press(Modifiers::NONE, Key::Enter);
        window.click_on(Role::ComboBox, "What to export");
        let names = ["Parts from the file", "Comparison of plan and file"];
        let count = names.iter().filter(|name| window.shows(name)).count();
        window.press(Modifiers::NONE, Key::Escape);
        window.press(Modifiers::NONE, Key::Escape);
        count
    };
    assert_eq!(contents(&mut window), 0);
    window.open_list();
    assert_eq!(contents(&mut window), 2);
}

#[test]
fn a_file_that_is_no_list_is_told_with_help() {
    let mut window = open("en-GB", smallest(1.0));
    let notice = ProjectNotice::ListNotImported(
        ListPurpose::Parts,
        "a.pdf".to_owned(),
        ImportFailure::OtherKind,
    );
    window.tell(notice);
    assert!(window.shows("a.pdf is no table that Spurwerk can read."));
    window.press(Modifiers::NONE, Key::F1);
    let guide = help::guide(GuideTopic::PartsFile, "en-GB");
    assert_eq!(*window.opened.borrow(), [guide]);
}

#[cfg(windows)]
#[test]
fn the_import_of_parts_looks_as_agreed() {
    let mut window = open("de-DE", smallest(1.0));
    window.import_parts(list());
    draw_alone(|| window.harness.snapshot("parts-import-small"));
}

#[cfg(windows)]
#[test]
fn both_lists_look_as_agreed_beside_each_other() {
    let mut window = open("de-DE", Vec2::new(1280.0, 700.0));
    window.open_list();
    draw_alone(|| window.harness.snapshot("parts-file"));
    window.pick("parts-file-view", "parts-file-view-comparison");
    draw_alone(|| window.harness.snapshot("parts-comparison"));
}
