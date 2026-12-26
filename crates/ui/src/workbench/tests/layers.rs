// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;

use spwk_geometry::api::Curve;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::ObjectId;

use super::*;

/// A plan with a straight on the first of two layers.
fn two_layers() -> Editor {
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let curve = Curve::between((0.0, 0.0).into(), (100.0, 0.0).into()).unwrap();
    let curves = vec![curve];
    editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
    editor.execute(Edit::AddLayer("Upper".to_owned())).unwrap();
    editor
}

fn open(editor: &Editor, language: &str) -> Window {
    let project = Arc::new(editor.project().clone());
    let project = ProjectState {
        project,
        ..ProjectState::default()
    };
    let mut window = Start {
        project,
        preferences: in_language(language),
        size: Vec2::new(1200.0, 800.0),
        ..Start::default()
    }
    .open();
    let title = window.text("panel-layers");
    window.click_on(Role::Tab, &title);
    window
}

impl Window {
    pub(super) fn enter(&mut self, label: &str, text: &str) {
        self.type_into(Role::TextInput, label, text);
    }

    /// Types a number into a field and confirms it.
    pub(super) fn enter_number(&mut self, label: &str, text: &str) {
        self.type_into(Role::SpinButton, label, text);
    }

    fn type_into(&mut self, role: Role, label: &str, text: &str) {
        let field = self.harness.get_by_role_and_label(role, label);
        field.focus();
        self.harness.run();
        self.press(Modifiers::COMMAND, Key::A);
        self.press(Modifiers::NONE, Key::Delete);
        self.harness
            .get_by_role_and_label(role, label)
            .type_text(text);
        self.harness.run();
        self.press(Modifiers::NONE, Key::Enter);
    }

    fn only_request(&self) -> String {
        let requests = self.files.requests();
        let [request] = requests.as_slice() else {
            panic!("{requests:?}");
        };
        request.clone()
    }

    fn show_project(&mut self, editor: &Editor) {
        let project = Arc::new(editor.project().clone());
        self.files.change(|content| content.state.project = project);
        self.harness.run();
    }

    fn layer_of_new_track(&mut self) -> Option<u64> {
        let state = self.harness.state_mut();
        let project = &state.project.state().project;
        let layer = state.views.layer_of_new_track(project);
        layer.map(ObjectId::number)
    }
}

#[test]
fn new_track_goes_on_the_layer_that_the_user_chose() {
    let editor = two_layers();
    let ids: Vec<_> = editor.project().track().layers().iter().collect();
    let ids: Vec<_> = ids.iter().map(|layer| Some(layer.id.number())).collect();
    let mut window = open(&editor, "en-GB");
    assert_eq!(window.layer_of_new_track(), ids[0]);
    window.click_on(Role::GridCell, "Upper");
    assert_eq!(window.layer_of_new_track(), ids[1]);
}

#[test]
fn a_locked_layer_takes_no_new_track() {
    let mut editor = two_layers();
    let mut upper = editor.project().track().layers()[1].clone();
    upper.is_locked = true;
    editor.execute(Edit::ChangeLayer(upper)).unwrap();
    let mut window = open(&editor, "en-GB");
    window.click_on(Role::GridCell, "Upper");
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "Locked");
    assert_eq!(window.layer_of_new_track(), None);
}

#[test]
fn an_added_layer_becomes_the_active_one() {
    let mut editor = two_layers();
    let mut window = open(&editor, "de-DE");
    window.click_on(Role::Button, "Ebene hinzufügen");
    let request = window.only_request();
    assert!(request.starts_with("Edit AddLayer"), "{request}");
    editor.execute(Edit::AddLayer(String::new())).unwrap();
    window.show_project(&editor);
    let newest = editor.project().track().layers()[2].id.number();
    assert_eq!(window.layer_of_new_track(), Some(newest));
}

#[test]
fn the_values_of_a_layer_can_be_changed() {
    for (change, expected) in [
        (("Name", "Yard"), r#"name: "Yard""#),
        (("Colour of the objects", "#c62828"), "[198, 40, 40]"),
    ] {
        let mut window = open(&two_layers(), "en-GB");
        window.enter(change.0, change.1);
        let request = window.only_request();
        assert!(request.contains(expected), "{request}");
    }
    let mut window = open(&two_layers(), "en-GB");
    window.click_on(Role::CheckBox, "Visible");
    let request = window.only_request();
    assert!(request.contains("is_visible: false"), "{request}");
}

#[test]
fn a_text_that_is_no_colour_stays_with_an_error() {
    let mut window = open(&two_layers(), "en-GB");
    window.enter("Colour of the objects", "red");
    assert_eq!(window.files.requests().len(), 0);
    let error = window.text("layer-colour-wrong");
    window.harness.get_by_value(&error);
    let field = Role::TextInput;
    let field = window
        .harness
        .get_by_role_and_label(field, "Colour of the objects");
    assert_eq!(field.value().as_deref(), Some("red"));
    window.enter("Colour of the objects", "");
    assert!(window.harness.query_by_value(&error).is_none());
    assert_eq!(window.files.requests().len(), 0);
}

#[test]
fn a_colour_that_is_hard_to_see_brings_a_hint() {
    for (colour, is_faint) in [([40, 40, 60], true), ([255, 214, 0], false)] {
        let mut editor = two_layers();
        let mut layer = editor.project().track().layers()[0].clone();
        layer.colour = Some(spwk_track::api::Colour(colour));
        editor.execute(Edit::ChangeLayer(layer)).unwrap();
        let window = open(&editor, "en-GB");
        let hint = window.text("layer-colour-faint");
        let shown = window.harness.query_by_value(&hint).is_some();
        assert_eq!(shown, is_faint, "{colour:?}");
    }
}

#[test]
fn only_an_empty_layer_can_be_deleted() {
    let mut window = open(&two_layers(), "en-GB");
    let delete = window
        .harness
        .get_by_role_and_label(Role::Button, "Delete layer");
    assert!(delete.accesskit_node().is_disabled());
    window.click_on(Role::GridCell, "Upper");
    window.click_on(Role::Button, "Delete layer");
    let request = window.only_request();
    assert!(request.starts_with("Edit RemoveLayer"), "{request}");
}

#[cfg(windows)]
#[test]
fn layers_look() {
    let mut editor = two_layers();
    let mut upper = editor.project().track().layers()[1].clone();
    upper.is_locked = true;
    upper.colour = Some(spwk_track::api::Colour([40, 40, 60]));
    editor.execute(Edit::ChangeLayer(upper)).unwrap();
    let mut window = open(&editor, "en-GB");
    window.click_on(Role::GridCell, "Upper");
    draw_alone(|| window.harness.snapshot("layers"));
}

#[test]
fn the_object_list_shows_one_layer() {
    let mut editor = two_layers();
    let mut first = editor.project().track().layers()[0].clone();
    first.is_visible = false;
    editor.execute(Edit::ChangeLayer(first)).unwrap();
    for language in LANGUAGES {
        let mut window = open(&editor, language);
        let title = window.text("panel-objects");
        window.click_on(Role::Tab, &title);
        let text = window.text("objects-all-hidden");
        assert!(window.harness.query_by_value(&text).is_some());

        let label = window.text("objects-layer");
        let (first, hidden) = if language == "de-DE" {
            ("Gerade 2", "Ebene 1 (ausgeblendet)")
        } else {
            ("Straight 2", "Layer 1 (hidden)")
        };
        window.pick_text(&label, hidden);
        window.harness.get_by_role_and_label(Role::GridCell, first);

        window.pick_text(&label, "Upper");
        let text = window.text("objects-none-on-layer");
        assert!(window.harness.query_by_value(&text).is_some());
    }
}
