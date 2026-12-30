// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit::harness;

/// Numbers with a comma, in millimetres.
#[derive(Debug)]
struct Plain;

impl NumberText for Plain {
    fn write(&self, value: f64) -> String {
        value.to_string().replace('.', ",")
    }

    fn read(&self, typed: &str) -> Option<f64> {
        typed.replace(',', ".").parse().ok()
    }

    fn unit(&self) -> &'static str {
        "mm"
    }
}

const MESSAGES: NumberMessages<'static> = NumberMessages {
    no_value: "Mixed",
    unreadable: "Not a number",
    out_of_range: "From 0 to 100",
};

#[derive(Debug)]
struct Desk {
    value: Option<f64>,
    commits: usize,
}

fn open<'a>(value: Option<f64>) -> Harness<'a, Desk> {
    let desk = Desk { value, commits: 0 };
    let mut harness = harness(Platform::Windows, desk, |ui, kit, desk: &mut Desk| {
        let field = NumberField::new("radius", "Radius", &Plain, MESSAGES)
            .range(0.0..=100.0)
            .step(0.5);
        if let Some(value) = field.show(ui, kit, desk.value) {
            desk.value = Some(value);
            desk.commits += 1;
        }
    });
    harness.key_press(Key::Tab);
    harness.run();
    harness
}

fn type_instead(harness: &mut Harness<'_, Desk>, text: &str) {
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    let field = harness.get_by_role(Role::SpinButton);
    field.type_text(text);
    harness.run();
}

#[test]
fn the_field_tells_its_number_and_its_unit() {
    let harness = open(Some(16.5));
    let field = harness.get_by_role_and_label(Role::SpinButton, "Radius");
    let node = field.accesskit_node();
    assert_eq!(node.value().as_deref(), Some("16,5 mm"));
    assert_eq!(node.numeric_value(), Some(16.5));
    assert_eq!(node.min_numeric_value(), Some(0.0));
    assert_eq!(node.max_numeric_value(), Some(100.0));
}

#[test]
fn a_number_counts_once_it_is_committed() {
    let mut harness = open(Some(16.5));
    type_instead(&mut harness, "22,5");
    assert_eq!(harness.state().commits, 0);
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().value, Some(22.5));
    type_instead(&mut harness, "30");
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(harness.state().value, Some(30.0));
    assert_eq!(harness.state().commits, 2);
}

#[test]
fn escape_goes_back() {
    let mut harness = open(Some(16.5));
    type_instead(&mut harness, "22,5");
    harness.key_press(Key::Escape);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().commits, 0);
    harness.get_by_value("16,5 mm");
}

#[test]
fn what_is_no_number_stays_with_an_error() {
    for (typed, message) in [("abc", "Not a number"), ("101", "From 0 to 100")] {
        let mut harness = open(Some(16.5));
        type_instead(&mut harness, typed);
        assert!(harness.query_by_value(message).is_none());
        harness.key_press(Key::Enter);
        harness.run();
        harness.get_by_value(message);
        let field = harness.get_by_role(Role::SpinButton);
        assert!(
            field
                .accesskit_node()
                .description()
                .unwrap()
                .contains(message)
        );
        assert_eq!(harness.state().commits, 0);
        type_instead(&mut harness, "7");
        assert!(harness.query_by_value(message).is_none());
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(harness.state().value, Some(7.0));
    }
}

#[test]
fn keys_change_the_number_by_steps_within_the_range() {
    let mut harness = open(Some(16.5));
    for (key, expected) in [
        (Key::ArrowUp, 17.0),
        (Key::ArrowDown, 16.5),
        (Key::PageUp, 21.5),
        (Key::PageDown, 16.5),
    ] {
        harness.key_press(key);
        harness.run();
        assert_eq!(harness.state().value, Some(expected), "{key:?}");
    }
    for _ in 0..5 {
        harness.key_press(Key::PageDown);
        harness.run();
    }
    assert_eq!(harness.state().value, Some(0.0));
}

#[test]
fn a_step_starts_from_what_is_typed() {
    let mut harness = open(Some(16.5));
    type_instead(&mut harness, "40");
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert_eq!(harness.state().value, Some(40.5));
}

#[test]
fn only_a_clearable_field_can_be_emptied() {
    let desk = Desk {
        value: Some(16.5),
        commits: 0,
    };
    let mut clearable = harness(Platform::Windows, desk, |ui, kit, desk: &mut Desk| {
        let field = NumberField::new("height", "Height", &Plain, MESSAGES);
        if let Some(value) = field.show_clearable(ui, kit, desk.value) {
            desk.value = value;
            desk.commits += 1;
        }
    });
    clearable.key_press(Key::Tab);
    clearable.run();
    clearable.key_press_modifiers(Modifiers::COMMAND, Key::A);
    clearable.key_press(Key::Delete);
    clearable.key_press(Key::Enter);
    clearable.run();
    assert_eq!(clearable.state().value, None);
    assert_eq!(clearable.state().commits, 1);
    let field = clearable.get_by_role(Role::SpinButton);
    assert_eq!(field.accesskit_node().value().as_deref(), Some("Mixed"));

    let mut other = open(Some(16.5));
    other.key_press_modifiers(Modifiers::COMMAND, Key::A);
    other.key_press(Key::Delete);
    other.key_press(Key::Enter);
    other.run();
    other.get_by_value("Not a number");
    assert_eq!(other.state().value, Some(16.5));
}

#[test]
fn different_values_take_a_new_one() {
    let mut harness = open(None);
    let field = harness.get_by_role(Role::SpinButton);
    assert_eq!(field.accesskit_node().value().as_deref(), Some("Mixed"));
    type_instead(&mut harness, "5");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().value, Some(5.0));
}

#[test]
fn the_shared_number_uses_the_host_unit_and_decimal_separator() {
    use flieder_egui::inputs::Number;
    use flieder_egui::inputs::NumberEvent;
    use flieder_egui::inputs::Scale;

    let mut app = harness(
        Platform::Windows,
        (String::new(), None),
        |ui, _, (draft, last)| {
            let scale = Scale::try_new(0.0..=100.0, 0.5)
                .expect("valid range")
                .with_step_aligned_pages();
            let field = Number::new(Id::unique("radius"), "Radius", scale)
                .unit(Plain.unit())
                .placeholder(MESSAGES.no_value)
                .clearable();
            if let Some(event) = field.show_optional(
                ui,
                draft,
                None,
                |typed| Plain.read(typed),
                |value| Plain.write(value),
            ) {
                *last = Some(event);
            }
        },
    );
    app.key_press(Key::Tab);
    app.run();
    let radius = app.get_by_role_and_label(Role::SpinButton, "Radius");
    assert!(radius.is_focused());
    radius.type_text("1,5");
    app.run();
    assert!(app.state().1.is_none());
    app.key_press(Key::ArrowUp);
    app.run();
    assert_eq!(app.state().1, Some(NumberEvent::Commit(2.0)));
}

#[test]
fn the_shared_number_keeps_a_missing_reading_empty() {
    use flieder_egui::inputs::Number;

    let mut app = harness(Platform::Windows, (), |ui, _, ()| {
        let field = Number::try_stepped(Id::unique("radius"), "Radius", 0.5)
            .expect("valid step")
            .unit(Plain.unit())
            .placeholder(MESSAGES.no_value);
        field.read_only(ui, None, |value| Plain.write(value));
    });
    app.key_press(Key::Tab);
    app.run();
    app.key_press(Key::ArrowUp);
    app.run();
    let radius = app.get_by_role_and_label(Role::SpinButton, "Radius");
    assert!(radius.is_focused());
    let node = radius.accesskit_node().data();
    assert!(node.is_read_only());
    assert_eq!(node.numeric_value(), None);
    assert_eq!(node.value(), Some(MESSAGES.no_value));
}
