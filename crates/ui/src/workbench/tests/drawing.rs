// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Drawing objects from the menu "Drawing", in the dialog and in the inspector.

use std::sync::Arc;

use glam::DVec2;
use spwk_geometry::api::Placement;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_track::api::DrawingShape;
use spwk_track::api::Laid;
use spwk_track::api::Purpose;
use spwk_ui_canvas::api::Figure;
use spwk_ui_canvas::api::Instrument;
use spwk_ui_canvas::api::Tool;

use super::*;
use crate::project_desk::ProjectAccess;

/// A window with one drawing object of this kind, which is selected.
pub(super) fn with(kind: &str, text: Option<&str>) -> Window {
    let mut window = track::editing();
    window.open_drawing("command-new-drawing");
    window.pick_text("Kind", kind);
    if let Some(text) = text {
        window.write("Text", text);
    }
    window.confirm("Add");
    assert!(!window.has_dialog());
    window
}

impl Window {
    pub(super) fn open_drawing(&mut self, command: &'static str) {
        let (menu, command) = (self.text("menu-drawing"), self.text(command));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
        assert!(self.has_dialog());
    }

    /// Types into a field of several lines.
    pub(super) fn write(&mut self, label: &str, text: &str) {
        self.write_in(Role::MultilineTextInput, label, text);
    }

    /// Writes `text` in a field in place of its text, and leaves the field with Tab.
    pub(super) fn write_in(&mut self, role: Role, label: &str, text: &str) {
        let field = self.harness.get_by_role_and_label(role, label);
        field.focus();
        self.harness.run();
        self.press(Modifiers::COMMAND, Key::A);
        self.harness
            .get_by_role_and_label(role, label)
            .type_text(text);
        self.harness.run();
        self.press(Modifiers::NONE, Key::Tab);
    }

    /// Types a link in the open dialog, over the inspector with a field of the same name.
    fn enter_link(&mut self, link: &str) {
        let dialog = self.harness.get_by_role(Role::Dialog);
        dialog
            .get_by_role_and_label(Role::TextInput, "Link")
            .focus();
        self.harness.run();
        self.press(Modifiers::COMMAND, Key::A);
        let dialog = self.harness.get_by_role(Role::Dialog);
        let field = dialog.get_by_role_and_label(Role::TextInput, "Link");
        field.type_text(link);
        self.harness.run();
        self.press(Modifiers::NONE, Key::Tab);
    }

    pub(super) fn shapes(&mut self) -> Vec<DrawingShape> {
        let state = self.harness.state_mut().project.state();
        let drawings = state.project.track().drawings();
        drawings.map(|drawing| drawing.shape.clone()).collect()
    }
}

#[test]
fn every_kind_is_made_in_the_dialog() {
    let kinds = [
        ("Line", Figure::Line),
        ("Dimension line", Figure::Dimension),
        ("Rectangle", Figure::Rectangle),
        ("Ellipse", Figure::Ellipse),
        ("Note", Figure::Note),
    ];
    for (name, figure) in kinds {
        let mut window = with(name, None);
        let shapes = window.shapes();
        assert_eq!(
            shapes.iter().filter_map(Figure::of).collect::<Vec<_>>(),
            [figure]
        );
        assert_eq!(window.selected_pieces(), 1);
    }
}

#[test]
fn a_text_is_only_added_with_words() {
    let mut window = track::editing();
    window.open_drawing("command-new-drawing");
    window.pick_text("Kind", "Text");
    window.confirm("Add");
    assert!(window.has_dialog());
    window.write("Text", "Station");
    window.confirm("Add");
    let shapes = window.shapes();
    let [DrawingShape::Text(label)] = shapes.as_slice() else {
        panic!("{shapes:?}");
    };
    assert_eq!(label.text, "Station");
}

#[test]
fn a_note_leads_to_a_page_of_the_web_or_nowhere() {
    let mut window = with("Note", Some("Buy a signal"));
    let open = window.text("command-open-link");
    assert!(!window.is_item_enabled("Drawing", &open));
    window.open_drawing("command-change-drawing");
    window.enter_link("somewhere");
    window.confirm("Apply");
    assert!(window.has_dialog());
    let error = window.text("drawing-link-wrong");
    assert!(window.harness.query_by_value(&error).is_some());
    window.enter_link("https://example.org/signal");
    window.confirm("Apply");
    assert!(!window.has_dialog());
    let shapes = window.shapes();
    let [DrawingShape::Note(note)] = shapes.as_slice() else {
        panic!("{shapes:?}");
    };
    assert_eq!(note.text, "Buy a signal");
    let link = note.link.as_ref().map(ToString::to_string);
    assert_eq!(link.as_deref(), Some("https://example.org/signal"));

    window.go_to_item("Drawing", &open);
    window.press(Modifiers::NONE, Key::Enter);
    let page = note.link.clone();
    assert_eq!(*window.opened.borrow(), page.map(Page::Web).as_slice());
}

/// A line that the inspector has made into benchwork with a flat timber of 44 mm.
fn with_timber(language: &'static str) -> Window {
    let mut editor = Editor::new(Project::default());
    let line = Edit::Annotate {
        shape: Figure::Line.shape(DVec2::ZERO, DVec2::X * 100.0),
        layer: Project::default().track().layers()[0].id,
    };
    editor.execute(line).unwrap();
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
    let purpose = |window: &mut Window| {
        let state = window.harness.state_mut().project.state();
        let mut drawings = state.project.track().drawings();
        drawings.next().unwrap().purpose
    };
    let stands_for = window.text("inspector-stands-for");
    let benchwork = window.text("purpose-benchwork");
    window.pick_text(&stands_for, &benchwork);
    assert_eq!(purpose(&mut window), Purpose::Benchwork(None));
    let label = window.text("inspector-timber-height");
    let shown = window.value(Role::SpinButton, &label);
    assert_eq!(shown, Some(window.text("value-not-set")));
    window.enter_number(&label, "44");
    let (laid, flat) = (window.text("inspector-laid"), window.text("laid-flat"));
    window.pick_text(&laid, &flat);
    let Purpose::Benchwork(Some(timber)) = purpose(&mut window) else {
        panic!("no timber");
    };
    assert_eq!(timber.laid, Laid::Flat);
    assert!((timber.height.millimetres() - 44.0).abs() < 1e-9);
    window
}

#[test]
fn a_line_becomes_benchwork_of_a_size() {
    for language in LANGUAGES {
        with_timber(language);
    }
}

#[cfg(windows)]
#[test]
fn benchwork_looks() {
    let mut window = with_timber("en-GB");
    draw_alone(|| window.harness.snapshot("benchwork"));
}
#[test]
fn the_inspector_changes_a_drawing_object_and_follows_an_undo() {
    let mut window = with("Rectangle", None);
    let field = window
        .harness
        .get_by_role_and_label(Role::SpinButton, "Width");
    field.focus();
    window.harness.run();
    window.press(Modifiers::COMMAND, Key::A);
    let field = window
        .harness
        .get_by_role_and_label(Role::SpinButton, "Width");
    field.type_text("321");
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    let width = |window: &mut Window| match window.shapes().as_slice() {
        [DrawingShape::Rectangle(frame)] => frame.width.millimetres(),
        shapes => panic!("{shapes:?}"),
    };
    assert!((width(&mut window) - 321.0).abs() < 1e-9);
    window.files.change(|content| {
        let editor = content.editor.as_mut().unwrap();
        editor.undo().unwrap();
        content.state.project = Arc::new(editor.project().clone());
    });
    window.harness.run();
    let shown = window.value(Role::SpinButton, "Width");
    assert_eq!(shown.as_deref(), Some("200 mm"));
}

#[test]
fn the_commands_for_the_selection_take_drawing_objects_too() {
    let mut window = with("Line", None);
    window.run_track("Add straight");
    window.press(Modifiers::COMMAND, Key::A);
    assert_eq!(window.selected_pieces(), 2);
    assert!(window.can_run_track("Mirror left to right"));
    assert!(!window.is_item_enabled("Drawing", "Change drawing object…"));
    window.run_track("Turn left");
    let shapes = window.shapes();
    let [DrawingShape::Line([from, to])] = shapes.as_slice() else {
        panic!("{shapes:?}");
    };
    let way = to - from;
    assert!((way.y / way.x - 15_f64.to_radians().tan()).abs() < 1e-9);
}

#[test]
fn a_tool_of_the_menu_stays_until_escape() {
    let mut window = track::editing();
    window.go_to_item("Drawing", "Rectangle");
    window.press(Modifiers::NONE, Key::Enter);
    let tool = |window: &mut Window| window.harness.state_mut().views.tool();
    assert_eq!(tool(&mut window), Tool::Annotate(Figure::Rectangle));
    window.press_on_plan(Key::Escape);
    assert_eq!(tool(&mut window), Tool::Select);
}

#[test]
fn a_project_that_can_only_be_read_can_be_measured() {
    let mut window = track::editing();
    window
        .files
        .change(|content| content.state.access = ProjectAccess::ReadOnly(Vec::new()));
    window.harness.run();
    assert!(!window.is_item_enabled("Drawing", "New drawing object by measures…"));
    window.go_to_item("Drawing", "Protractor");
    window.press(Modifiers::NONE, Key::Enter);
    let tool = window.harness.state_mut().views.tool();
    assert_eq!(tool, Tool::Measure(Instrument::Protractor));
}

#[test]
fn the_dialog_fits_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        let mut window = Start {
            preferences: in_language(language),
            size: smallest(1.0),
            ..Start::default()
        }
        .open();
        window.open_drawing("command-new-drawing");
        let kind = window.text("drawing-kind");
        for name in ["drawing-dimension", "drawing-rectangle", "drawing-note"] {
            let name = window.text(name);
            window.pick_text(&kind, &name);
            for _ in 0..8 {
                let dialog = window.harness.get_by_role(Role::Dialog).rect();
                assert_fits_in(&window, dialog, &format!("{name} in {language}"));
                window.press(Modifiers::NONE, Key::Tab);
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn drawing_dialog_look() {
    let mut window = Start {
        preferences: in_language("de-DE"),
        size: Vec2::new(800.0, 600.0),
        ..Start::default()
    }
    .open();
    window.open_drawing("command-new-drawing");
    window.pick_text("Art", "Notiz");
    window.write("Text", "Signal am Gleis 2\nfehlt noch");
    draw_alone(|| window.harness.snapshot("drawing-object"));
}

#[test]
fn a_dimension_line_begins_at_the_selected_track_and_follows_it() {
    let mut window = track::editing();
    window.run_track("Add straight");
    window.open_drawing("command-new-drawing");
    window.confirm("Add");
    let measured = |window: &mut Window| {
        let shapes = window.shapes();
        let [DrawingShape::Dimension(dimension)] = shapes.as_slice() else {
            panic!("{shapes:?}");
        };
        *dimension
    };
    let before = measured(&mut window);
    let piece = window.harness.state_mut().project.state().project.track();
    let piece = Arc::clone(piece.pieces().next().unwrap());
    let ends: Vec<_> = piece.endpoints().map(|(_, end)| end.position).collect();
    assert_eq!(before.ends.to_vec(), ends);

    window.files.change(|content| {
        let editor = content.editor.as_mut().unwrap();
        let movement = Placement::new(DVec2::new(0.0, 40.0), Angle::ZERO);
        let pieces = [piece.id].into();
        editor.execute(Edit::Move { pieces, movement }).unwrap();
        content.state.project = Arc::new(editor.project().clone());
    });
    window.harness.run();
    let after = measured(&mut window);
    assert_eq!(after.ends, before.ends.map(|end| end + DVec2::Y * 40.0));
}
