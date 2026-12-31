// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A single title above the calibrated drawing stays local to the export.

use std::sync::Arc;

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;

use super::LANGUAGES;
use super::ProjectState;
use super::Window;
use super::exports;
use super::smallest;

const NAME: &str =
    "Northern Harbour station with the entire goods yard and all approaches from the west";

fn open(language: &str, scale: f32) -> Window {
    let source = exports::long_track(200.0);
    let mut editor = Editor::new((*source.project).clone());
    let settings = editor
        .project()
        .settings()
        .clone()
        .with_title(NAME.to_owned())
        .unwrap();
    editor.execute(Edit::ChangeSettings(settings)).unwrap();
    let project = ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    };
    exports::open_with(project, language, smallest(scale))
}

#[test]
fn the_short_title_is_only_for_this_sheet() {
    for language in LANGUAGES {
        let mut window = open(language, 1.0);
        let label = if language == "de-DE" {
            "Kurzer Blatttitel"
        } else {
            "Short sheet title"
        };
        window.harness.get_by_role_and_label(Role::TextInput, label);
        let no_fit = window.text("export-no-fit");
        assert!(window.harness.query_by_value(&no_fit).is_none());
        window.choose_file();
        assert!(window.has_dialog());
        window
            .files
            .change(|content| assert_eq!(content.questions.len(), 0));
        assert_eq!(window.focused().as_deref(), Some(label));
        let field = window.harness.get_by_role_and_label(Role::TextInput, label);
        field.type_text("Nord");
        window.harness.run();
        assert!(
            window
                .harness
                .query_by_value(&window.text("export-sheet-preview"))
                .is_none()
        );
        window.choose_file();
        window.answer_with("pdf", "/plans/Nord.pdf");
        assert_eq!(
            window.files.requests(),
            [format!(
                "pdf into Nord.pdf with the title '{NAME}' on sheet 'Nord'"
            )]
        );
    }
}

#[test]
fn the_sheet_title_fits_the_smallest_window() {
    for language in LANGUAGES {
        for scale in super::UiScale::STEPS {
            let mut window = open(language, scale.factor());
            let case = format!("{language} at {}%", scale.percent());
            let name = window.text("export-sheet-title");
            assert_eq!(window.focused().as_deref(), Some(name.as_str()));
            for _ in 0..5 {
                window.dialog_fits(&case);
                window.press(Modifiers::NONE, Key::Tab);
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn the_sheet_title_explains_the_missing_preview() {
    let mut window = open("de-DE", 1.0);
    super::draw_alone(|| window.harness.snapshot("export-sheet-title"));
    let label = window.text("export-sheet-title");
    window
        .harness
        .get_by_role_and_label(Role::TextInput, &label)
        .type_text("Nord – Gleisplan");
    window.harness.run();
    super::draw_alone(|| window.harness.snapshot("export-sheet-preview"));
}

#[test]
fn the_sheet_title_does_not_follow_the_plan_into_a_list() {
    let mut window = open("de-DE", 1.0);
    let name = window.text("export-sheet-title");
    window
        .harness
        .get_by_role_and_label(Role::TextInput, &name)
        .type_text("Nord");
    window.harness.run();
    window.pick("export-what", "export-parts-list");
    assert!(
        window
            .harness
            .query_by_role_and_label(Role::TextInput, &name)
            .is_none()
    );
    window.choose_file();
    window.answer_with("pdf", "/plans/List.pdf");
    assert_eq!(
        window.files.requests(),
        [format!("pdf into List.pdf with the title '{NAME}'")]
    );
}

#[test]
fn a_long_draft_must_fit_before_export() {
    let mut window = open("en-GB", 2.0);
    let name = window.text("export-sheet-title");
    window
        .harness
        .get_by_role_and_label(Role::TextInput, &name)
        .type_text(NAME);
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.run_steps(3);
    window
        .files
        .change(|content| assert_eq!(content.questions.len(), 0));
    assert_eq!(window.focused().as_deref(), Some(name.as_str()));
    let error = window.text("export-sheet-preview");
    window.harness.get_by_value(&error);
    window.press(Modifiers::COMMAND, Key::A);
    window
        .harness
        .get_by_role_and_label(Role::TextInput, &name)
        .type_text("Harbour");
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.run_steps(3);
    window.answer_with("pdf", "/plans/Harbour.pdf");
    assert_eq!(
        window.files.requests(),
        [format!(
            "pdf into Harbour.pdf with the title '{NAME}' on sheet 'Harbour'"
        )]
    );
}

#[test]
fn the_layers_tab_can_be_reached_after_dismissing_the_dialog() {
    for language in LANGUAGES {
        let mut window = open(language, 0.8);
        window.press(Modifiers::NONE, Key::Escape);
        assert!(!window.has_dialog());
        let title = window.text("panel-layers");
        window
            .harness
            .get_by_role_and_label(Role::Tab, &title)
            .click_accesskit();
        window.harness.run();
        let item = window.harness.output().shapes.iter()
            .find(|item| matches!(&item.shape, eframe::egui::Shape::Text(text) if text.galley.text() == title))
            .expect("active tab label");
        let text = item.shape.visual_bounding_rect();
        assert!(
            item.clip_rect.expand(1.0).contains_rect(text),
            "{title}: {text:?} in {:?}",
            item.clip_rect
        );
    }
}

#[test]
fn escape_restores_the_sheet_title_before_it_closes_the_dialog() {
    let mut window = open("en-GB", 1.0);
    let name = window.text("export-sheet-title");
    window
        .harness
        .get_by_role_and_label(Role::TextInput, &name)
        .type_text("Harbour");
    window.harness.run();
    window.press(Modifiers::NONE, Key::Tab);
    let field = window.harness.get_by_role_and_label(Role::TextInput, &name);
    field.focus();
    window.harness.run();
    window.press(Modifiers::COMMAND, Key::A);
    window
        .harness
        .get_by_role_and_label(Role::TextInput, &name)
        .type_text("Wrong");
    window.harness.run();
    window.press(Modifiers::NONE, Key::Escape);
    assert!(window.has_dialog());
    assert_eq!(
        window.value(Role::TextInput, &name).as_deref(),
        Some("Harbour")
    );
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests().len(), 0);
}

#[test]
fn the_title_is_only_requested_when_the_line_does_not_fit() {
    let mut window = open("de-DE", 1.0);
    let name = window.text("export-sheet-title");
    window.harness.get_by_role_and_label(Role::TextInput, &name);
    window.pick_text(&window.text("export-paper"), "A1");
    assert!(
        window
            .harness
            .query_by_role_and_label(Role::TextInput, &name)
            .is_none()
    );
    window.pick_text(&window.text("export-paper"), "A4");
    window.harness.get_by_role_and_label(Role::TextInput, &name);
}
