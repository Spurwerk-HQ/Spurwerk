// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Heights, grades and the bed of track.

use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_track::api::BedChange;
use spwk_track::api::Cover;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

use super::*;

/// A window with `count` joined straights of 100 mm, all selected.
fn straights(count: u32, language: &str) -> Window {
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let ends = (0..count).map(|number| f64::from(number) * 100.0);
    let curves = ends.map(|x| Curve::between((x, 0.0).into(), (x + 100.0, 0.0).into()).unwrap());
    let curves = curves.collect();
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    let mut window = Start {
        project: ProjectState {
            project: Arc::new(editor.project().clone()),
            ..ProjectState::default()
        },
        preferences: in_language(language),
        ..Start::default()
    }
    .open();
    window.files.change(|content| content.editor = Some(editor));
    window.press(Modifiers::COMMAND, Key::A);
    window
}

impl Window {
    fn beds(&mut self) -> Vec<TrackBed> {
        let project = &self.harness.state_mut().project.state().project;
        project.track().pieces().map(|piece| piece.bed).collect()
    }
}

#[test]
fn heights_are_set_and_removed_and_show_the_grade() {
    let mut window = straights(1, "en-GB");
    let height = |window: &Window, label| window.value(Role::SpinButton, label);
    assert_eq!(height(&window, "Height 1").as_deref(), Some("Not set"));
    window.enter_number("Height 1", "0");
    assert_eq!(
        height(&window, "Height 2").as_deref(),
        Some("0 (worked out)")
    );
    let grade = |window: &Window| window.value(Role::TextInput, "Grade 1 to 2");
    window.enter_number("Height 2", "2.5");
    assert_eq!(grade(&window).as_deref(), Some("2.5\u{a0}% up"));
    window.enter_number("Height 2", "");
    assert_eq!(grade(&window).as_deref(), Some("Level"));
}

#[test]
fn a_bed_changes_for_all_selected_track() {
    let mut window = straights(2, "en-GB");
    window.click_on(Role::CheckBox, "Hidden from view");
    window.pick_text("Lies on", "Bridge");
    let expected = TrackBed::default()
        .with(BedChange::Cover(Cover::Hidden))
        .with(BedChange::Support(Support::Bridge));
    assert_eq!(window.beds(), [expected; 2]);
}

#[test]
fn the_view_shows_heights_and_grades_when_asked() {
    for language in LANGUAGES {
        let mut window = straights(1, language);
        let label = window.text("inspector-bed");
        let _bed = window.harness.get_by_role_and_label(Role::Group, &label);
        assert_eq!(window.harness.state().views.overlay(), None);
        let (menu, item) = (
            window.text("menu-view"),
            window.text("command-show-heights"),
        );
        for expected in [Some(crate::overlay::Overlay::Heights), None] {
            window.go_to_item(&menu, &item);
            window.press(Modifiers::NONE, Key::Enter);
            assert_eq!(window.harness.state().views.overlay(), expected);
        }
    }
}
