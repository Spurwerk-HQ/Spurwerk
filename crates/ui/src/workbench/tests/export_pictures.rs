// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exporting a plan with the user's images.

use std::sync::Arc;

#[cfg(windows)]
use spwk_attachment::api::Attachment;
#[cfg(windows)]
use spwk_testkit::api::sample_jpeg;
#[cfg(windows)]
use spwk_testkit::api::sample_photo;
use spwk_testkit::api::sample_photos;
use spwk_track::api::Alternative;

use super::*;
#[cfg(windows)]
use crate::project_desk::ProjectMessage;

const DESCRIPTION: &str = "Description: Image to note 1: Depot";
const DECORATION: &str = "Only decoration: Image to note 1";

/// The dialog over a plan with two images, of which the user has `said` this.
fn open(said: [Alternative; 2], language: &str, size: Vec2) -> Window {
    let project = ProjectState {
        project: Arc::new(sample_photos(said)),
        ..ProjectState::default()
    };
    let mut window = Start {
        project,
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open();
    let (menu, command) = (window.text("menu-file"), window.text("command-export"));
    window.go_to_item(&menu, &command);
    window.press(Modifiers::NONE, Key::Enter);
    window
}

fn undescribed() -> Window {
    let said = [Alternative::Missing, Alternative::Missing];
    open(said, "en-GB", smallest(1.0))
}

/// What the window asked for, apart from images.
fn requests(window: &Window) -> Vec<String> {
    let all = window.files.requests().into_iter();
    all.filter(|one| !one.starts_with("read an image"))
        .collect()
}

#[test]
fn no_pdf_is_written_until_every_image_is_described() {
    let mut window = undescribed();
    window.choose_file();
    assert!(window.has_dialog());
    window
        .files
        .change(|content| assert_eq!(content.questions.len(), 0));
    assert_eq!(window.focused().as_deref(), Some(DESCRIPTION));
    let field = window
        .harness
        .get_by_role_and_label(Role::MultilineTextInput, DESCRIPTION);
    field.type_text("A depot with two tracks");
    window.harness.run();
    window
        .harness
        .get_by_role_and_label(Role::CheckBox, DECORATION)
        .click_accesskit();
    window.harness.run();
    let decoration = window
        .harness
        .get_by_role_and_label(Role::CheckBox, DECORATION);
    assert_eq!(decoration.accesskit_node().toggled(), Some(Toggled::True));
    window.choose_file();
    window.answer_with("pdf", "/plans/Harbour.pdf");
    let requests = requests(&window);
    let [edit, export] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(edit.starts_with("Edit Redraw"), "{edit}");
    assert!(edit.contains("Text(\"A depot with two tracks\")"), "{edit}");
    assert!(edit.contains("Decorative"), "{edit}");
    assert_eq!(export, "pdf into Harbour.pdf with the title 'Harbour'");
}

#[test]
fn a_described_image_is_not_asked_for_again() {
    let said = [
        Alternative::Text("A depot".to_owned()),
        Alternative::Decorative,
    ];
    let mut window = open(said, "en-GB", smallest(1.0));
    assert!(window.harness.query_by_label(DESCRIPTION).is_none());
    window.choose_file();
    window.answer_with("pdf", "/plans/Harbour.pdf");
    let expected = ["pdf into Harbour.pdf with the title 'Harbour'"];
    assert_eq!(requests(&window), expected);
}

#[test]
fn without_the_images_nothing_is_asked_about_them() {
    let mut window = undescribed();
    let label = window.text("export-pictures");
    window
        .harness
        .get_by_role_and_label(Role::CheckBox, &label)
        .click_accesskit();
    window.harness.run();
    assert!(window.harness.query_by_label(DESCRIPTION).is_none());
    window.choose_file();
    window.answer_with("pdf", "/plans/Harbour.pdf");
    assert_eq!(requests(&window).len(), 1);
}

#[test]
fn the_file_can_have_another_language_than_the_window() {
    let mut window = undescribed();
    let field = window.text("export-language");
    window.pick_text(&field, "Deutsch (Deutschland)");
    let (_, description) = window.preview();
    assert!(description.starts_with("Gleisplan"), "{description}");
    window.pick("export-what", "export-parts-list");
    window.pick("export-format", "export-csv-name");
    window.choose_file();
    window.answer_with("csv", "/lists/Parts.csv");
    let expected = ["parts-csv into Parts.csv in de-DE"];
    assert_eq!(requests(&window), expected);
}

#[test]
fn each_image_is_read_once() {
    let mut window = undescribed();
    window.pick("export-orientation", "export-landscape");
    let expected = ["image/jpeg", "image/png"].map(|name| format!("read an image of type {name}"));
    let mut read = window.files.requests();
    read.sort();
    assert_eq!(read, expected);
}

#[test]
fn the_dialog_fits_at_every_scale() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let size = smallest(scale.factor());
            let said = [Alternative::Missing, Alternative::Missing];
            let mut window = open(said, language, size);
            let case = format!("{language} at {} %", scale.percent());
            for _ in 0..12 {
                window.dialog_fits(&case);
                window.press(Modifiers::NONE, Key::Tab);
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn the_dialog_shows_the_images_as_designed() {
    let said = [Alternative::Missing, Alternative::Decorative];
    let mut window = open(said, "en-GB", Vec2::new(1100.0, 720.0));
    let files = [sample_photo("someone"), sample_jpeg()];
    let images = files.map(|file| {
        let image = Attachment::new(&file, "").unwrap();
        let small = spwk_image_decoder::api::thumbnail(&image, 64).unwrap();
        ProjectMessage::Image(image.hash(), Some(Arc::new(small)))
    });
    window
        .files
        .change(|content| content.messages.extend(images));
    window.harness.run_steps(3);
    window.pick("export-orientation", "export-landscape");
    draw_alone(|| window.harness.snapshot("export-dialog-pictures"));
}
