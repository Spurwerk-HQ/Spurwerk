// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::OutputCommand;
use eframe::egui::accesskit::Invalid;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit::harness;

const NAME: &str = "Name";

/// The value of the form and every change of it.
struct Form {
    value: String,
    commits: Vec<String>,
}

fn form(error: Option<&'static str>, access: FieldAccess) -> Harness<'static, Form> {
    let form = Form {
        value: "Siding".to_owned(),
        commits: Vec::new(),
    };
    harness(Platform::Windows, form, move |ui, kit, form| {
        let field = TextField::new("name", NAME)
            .hint("Shown on the plan")
            .error(error)
            .access(access);
        if let Some(value) = field.show(ui, kit, &form.value) {
            form.value.clone_from(&value);
            form.commits.push(value);
        }
        TextField::new("other", "Other").show(ui, kit, "");
    })
}

fn field<'tree>(harness: &'tree Harness<'_, Form>) -> Node<'tree> {
    harness.get_by_role_and_label(Role::TextInput, NAME)
}

fn focus_and_type(harness: &mut Harness<'_, Form>, text: &str) {
    harness.key_press(Key::Tab);
    harness.run();
    assert!(field(harness).is_focused());
    harness.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    harness.run();
    field(harness).type_text(text);
    harness.run();
}

#[test]
fn tells_its_name_value_and_hint() {
    let harness = form(None, FieldAccess::Editable);
    let node = field(&harness);
    let node = node.accesskit_node();
    assert_eq!(node.value().as_deref(), Some("Siding"));
    assert_eq!(node.description().as_deref(), Some("Shown on the plan"));
    assert_eq!(node.data().invalid(), None);
    assert!(!node.is_read_only());
}

#[test]
fn tells_what_is_wrong_and_announces_it() {
    let harness = form(Some("The name is taken"), FieldAccess::Editable);
    let node = field(&harness);
    let node = node.accesskit_node();
    assert_eq!(node.data().invalid(), Some(Invalid::True));
    assert_eq!(
        node.description().as_deref(),
        Some("The name is taken\nShown on the plan")
    );
    let error = harness.get_by_value("The name is taken");
    assert_eq!(error.accesskit_node().live(), Live::Polite);
}

#[test]
fn the_read_only_field_copies_the_selection_without_a_commit() {
    let mut window = form(None, FieldAccess::ReadOnly);
    window.key_press(Key::Tab);
    window.run();
    assert!(field(&window).is_focused());
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    window.run();
    window.event(Event::Copy);
    window.step();
    assert!(
        window
            .output()
            .platform_output
            .commands
            .iter()
            .any(|command| {
                matches!(command, OutputCommand::CopyText(text) if text == &window.state().value)
            })
    );
    assert_eq!(window.state().commits.len(), 0);
}

#[test]
fn a_pasted_text_loses_what_disguises_it() {
    let mut harness = form(None, FieldAccess::Editable);
    focus_and_type(&mut harness, "Yard\u{202e} 2\u{200f}");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().commits, ["Yard 2"]);
}

#[test]
fn a_value_that_cannot_change_says_so() {
    let mut harness = form(None, FieldAccess::ReadOnly);
    assert!(field(&harness).accesskit_node().is_read_only());
    focus_and_type(&mut harness, "Yard");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().commits.len(), 0);
}

#[test]
fn enter_commits_and_keeps_the_focus() {
    let mut harness = form(None, FieldAccess::Editable);
    focus_and_type(&mut harness, "Yard");
    assert_eq!(harness.state().commits.len(), 0, "nothing while typing");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().commits, ["Yard"]);
    assert!(field(&harness).is_focused());
}

#[test]
fn leaving_the_field_commits_once() {
    let mut harness = form(None, FieldAccess::Editable);
    focus_and_type(&mut harness, "Yard");
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::TextInput, "Other")
            .is_focused()
    );
    assert_eq!(harness.state().commits, ["Yard"]);
}

#[test]
fn a_click_elsewhere_commits_too() {
    let mut harness = form(None, FieldAccess::Editable);
    focus_and_type(&mut harness, "Yard");
    harness
        .get_by_role_and_label(Role::TextInput, "Other")
        .click();
    harness.run();
    assert_eq!(harness.state().commits, ["Yard"]);
}

#[test]
fn escape_goes_back_to_the_value() {
    let mut harness = form(None, FieldAccess::Editable);
    focus_and_type(&mut harness, "Yard");
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(field(&harness).value().as_deref(), Some("Siding"));
    assert!(field(&harness).is_focused());
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(harness.state().commits.len(), 0);
}

#[test]
fn assistive_technology_sets_the_value() {
    let mut harness = form(None, FieldAccess::Editable);
    field(&harness).set_text_value_accesskit("Yard");
    harness.run();
    assert_eq!(harness.state().commits, ["Yard"]);
}

#[test]
fn a_field_of_several_lines_goes_on_with_enter_and_commits_when_left() {
    let commits: Vec<String> = Vec::new();
    let mut harness = harness(Platform::Windows, commits, |ui, kit, commits| {
        let field = TextField::new("note", NAME).extent(TextExtent::Lines);
        commits.extend(field.show(ui, kit, "One"));
        TextField::new("other", "Other").show(ui, kit, "");
        assert!(!keys::is_pressed(ui, Key::Enter), "the field took the key");
    });
    harness.key_press(Key::Tab);
    harness.run();
    let note = |harness: &Harness<'static, Vec<String>>| {
        let node = harness.get_by_role_and_label(Role::MultilineTextInput, NAME);
        node.value()
    };
    harness.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::End);
    harness.key_press(Key::Enter);
    harness.run();
    harness
        .get_by_role_and_label(Role::MultilineTextInput, NAME)
        .type_text("Two");
    harness.run();
    assert_eq!(note(&harness).as_deref(), Some("One\nTwo"));
    assert_eq!(harness.state().len(), 0);
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(
        harness.state().first().map(String::as_str),
        Some("One\nTwo")
    );
}
