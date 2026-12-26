// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Copying, cutting and pasting track.

use std::sync::Arc;

use glam::DVec2;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Scale;

use super::*;

impl Window {
    /// Where the pieces of the plan begin.
    fn starts(&mut self) -> Vec<DVec2> {
        let workbench = self.harness.state_mut();
        let pieces = workbench.project.state().project.track().pieces();
        pieces.map(|piece| piece.start().position).collect()
    }
}

#[test]
fn copies_lie_beside_the_original_and_are_selected() {
    let mut window = track::editing();
    window.run_track("Add straight");
    assert!(!window.is_item_enabled("Edit", "Paste"));
    window.press(Modifiers::COMMAND, Key::C);
    window.press(Modifiers::COMMAND, Key::V);
    window.press(Modifiers::COMMAND, Key::V);
    let step = Project::default().settings().grid_spacing().millimetres();
    let beside = DVec2::new(step, -step);
    assert_eq!(window.starts(), [DVec2::ZERO, beside, beside * 2.0]);
    assert_eq!(window.harness.state().views.selection().objects().len(), 1);
    let track = window.harness.state_mut().project.state().project.track();
    let last = track.last_id();
    assert!(window.harness.state().views.selection().contains(last));
}

#[test]
fn cut_track_goes_to_its_place_in_another_project() {
    let mut window = track::editing();
    window.run_track("Add straight");
    window.press(Modifiers::COMMAND, Key::X);
    assert_eq!(window.starts(), []);
    window.files.change(|content| {
        content.state.opening += 1;
        content.state.project = Arc::default();
        content.editor = Some(Editor::new(Project::default()));
    });
    window.harness.run();
    window.press(Modifiers::COMMAND, Key::V);
    assert_eq!(window.starts(), [DVec2::ZERO]);
}

#[test]
fn track_of_another_scale_is_pasted_only_after_a_warning() {
    let scaled = |ratio| {
        let mut editor = Editor::new(Project::default());
        let settings = editor.project().settings().clone();
        let settings = settings.with_scale(Some(Scale::new(ratio).unwrap()));
        editor.execute(Edit::ChangeSettings(settings)).unwrap();
        editor
    };
    let mut window = track::editing();
    let show = |window: &mut Window, editor: Editor| {
        window.files.change(|content| {
            content.state.opening += 1;
            content.state.project = Arc::new(editor.project().clone());
            content.editor = Some(editor);
        });
        window.harness.run();
    };
    show(&mut window, scaled(87.0));
    window.run_track("Add straight");
    window.press(Modifiers::COMMAND, Key::C);
    show(&mut window, scaled(160.0));
    window.press(Modifiers::COMMAND, Key::V);
    let text = "The copied track is of scale H0, and this Project is of scale N. The track keeps \
                its size.";
    window.harness.get_by_value(text);
    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(window.starts(), []);
    window.press(Modifiers::COMMAND, Key::V);
    window.click("Paste");
    assert_eq!(window.starts(), [DVec2::ZERO]);

    show(&mut window, scaled(160.0));
    window.press(Modifiers::COMMAND, Key::V);
    assert!(window.is_asking());
}

#[test]
fn another_version_of_an_article_is_not_mixed_in() {
    let (first, catalogue) = arrange::with_left_turnout("a", 2);
    let (second, _) = arrange::with_left_turnout("b", 2);
    let project = ProjectState {
        project: first.project().clone().into(),
        catalogue,
        ..ProjectState::default()
    };
    let mut window = Start {
        project,
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::A);
    window.press(Modifiers::COMMAND, Key::C);
    window.files.change(|content| {
        content.state.opening += 1;
        content.state.project = second.project().clone().into();
        content.editor = Some(second);
    });
    window.harness.run();
    window.press(Modifiers::COMMAND, Key::V);
    let text = "This Project uses another version of article S1. Nothing was changed.";
    assert_eq!(window.harness.query_all_by_label_contains(text).count(), 1);
    assert_eq!(window.files.requests().len(), 0);
}

#[test]
fn track_without_its_article_is_neither_copied_nor_cut() {
    let (editor, _) = arrange::with_left_turnout("a", 2);
    let project = ProjectState {
        project: editor.project().clone().into(),
        ..ProjectState::default()
    };
    let mut window = Start {
        project,
        ..Start::default()
    }
    .open();
    window.files.change(|content| content.editor = Some(editor));
    window.press(Modifiers::COMMAND, Key::A);
    window.press(Modifiers::COMMAND, Key::X);
    assert!(window.has_dialog());
    assert_eq!(window.files.requests().len(), 0);
}
