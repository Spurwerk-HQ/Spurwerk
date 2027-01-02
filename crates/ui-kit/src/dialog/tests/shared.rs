// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A form opened from a command with the workbench as its focus return target.

use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use flieder_egui::dialog;
use flieder_egui::dialog::Choice;
use flieder_egui::dialog::FormAnchor;
use flieder_egui::dialog::Outcome;
use flieder_egui::inputs::Edit;

use crate::button::Button;
use crate::style;
use crate::test_kit;

#[derive(Default)]
struct Editor {
    open: bool,
    name: String,
    saved: Option<String>,
}

#[test]
fn the_shared_form_returns_focus_to_the_workbench_after_submission() {
    for platform in test_kit::PLATFORMS {
        let mut app = test_kit::harness(platform, Editor::default(), |ui, kit, editor| {
            let target = Button::new("objects", "Objects").show(ui, kit);
            let anchor = FormAnchor::new(Id::unique("rename"), target.id);
            let view = style::view(kit).expect("standard palette");
            let choices = [
                Choice::primary(0, "Rename", &view.palette),
                Choice::cancel(1, "Cancel"),
            ];
            let result = dialog::form_at(ui, anchor, editor.open, "Object", &choices, |ui| {
                let field = Edit::new(Id::unique("name"), "Name");
                let response = field.show_response(ui, &mut editor.name, "");
                if response.submitted {
                    assert_eq!(editor.name, "Station");
                }
                !editor.name.trim().is_empty()
            });
            match result {
                Outcome::Pending => return,
                Outcome::Chosen(0) => editor.saved = Some(editor.name.clone()),
                Outcome::Chosen(1) | Outcome::Dismissed => {}
                Outcome::Chosen(other) => panic!("unknown choice {other}"),
            }
            editor.open = false;
        });
        app.key_press(Key::Tab);
        app.run();
        assert!(app.get_by_label("Objects").is_focused());
        app.state_mut().open = true;
        app.run();
        let name = app.get_by_role_and_label(Role::TextInput, "Name");
        assert!(name.is_focused());
        assert!(app.get_by_label("Rename").accesskit_node().is_disabled());
        name.type_text("Station");
        app.run();
        assert!(app.state().saved.is_none());
        assert_eq!(
            app.get_by_label("Rename").accesskit_node().role(),
            Role::DefaultButton
        );
        app.key_press(Key::Enter);
        app.run();
        assert_eq!(app.state().saved.as_deref(), Some("Station"));
        assert!(app.get_by_label("Objects").is_focused());
    }
}
