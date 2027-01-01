// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::ShortcutError;

use super::*;
use crate::platform::Platform;
use crate::test_kit::focused;
use crate::test_kit::harness;

const LABEL: &str = "Settings";
const PROMPT: &str = "Press the new keys";

type Inputs = Vec<ShortcutInput>;

fn recorder(platform: Platform) -> Harness<'static, Inputs> {
    let mut harness = harness(platform, Inputs::new(), |ui, kit, inputs| {
        let field = ShortcutField::new("settings", LABEL, PROMPT)
            .keys(Some("Ctrl+K"))
            .error(Some("Taken"));
        inputs.extend(field.show(ui, kit));
        ui.label("Below");
    });
    harness.key_press(Key::Tab);
    harness.run();
    harness
}

fn field<'tree>(harness: &'tree Harness<'_, Inputs>) -> Node<'tree> {
    harness.get_by_role_and_label(Role::Button, LABEL)
}

fn value(harness: &Harness<'_, Inputs>) -> Option<String> {
    field(harness).accesskit_node().value()
}

fn record(harness: &mut Harness<'_, Inputs>, modifiers: Modifiers, key: Key) {
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(value(harness).as_deref(), Some(PROMPT));
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

#[test]
fn tells_its_name_its_keys_and_what_is_wrong() {
    let harness = recorder(Platform::Windows);
    assert_eq!(focused(&harness).as_deref(), Some(LABEL));
    assert_eq!(value(&harness).as_deref(), Some("Ctrl+K"));
    let node = field(&harness);
    let description = node.accesskit_node().description();
    assert_eq!(description.as_deref(), Some("Taken"));
}

#[test]
fn records_the_keys_pressed_after_its_activation() {
    let mut harness = recorder(Platform::Windows);
    let modifiers = Modifiers::COMMAND | Modifiers::SHIFT;
    record(&mut harness, modifiers, Key::S);
    let expected = "Primary+Shift+S".parse().unwrap();
    assert_eq!(*harness.state(), [ShortcutInput::Pressed(expected)]);
    assert_eq!(value(&harness).as_deref(), Some("Ctrl+K"));
}

#[test]
fn records_the_keys_that_egui_turns_into_clipboard_events() {
    let mut harness = recorder(Platform::Windows);
    harness.key_press(Key::Enter);
    harness.run();
    harness.event(Event::Copy);
    harness.run();
    let expected = "Primary+C".parse().unwrap();
    assert_eq!(*harness.state(), [ShortcutInput::Pressed(expected)]);
}

#[test]
fn escape_keeps_the_shortcut() {
    let mut harness = recorder(Platform::Windows);
    record(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(*harness.state(), []);
    assert_eq!(value(&harness).as_deref(), Some("Ctrl+K"));
    assert_eq!(focused(&harness).as_deref(), Some(LABEL));
}

#[test]
fn delete_removes_the_shortcut() {
    for key in [Key::Delete, Key::Backspace] {
        let mut harness = recorder(Platform::Windows);
        record(&mut harness, Modifiers::NONE, key);
        assert_eq!(*harness.state(), [ShortcutInput::Removed]);
        harness.key_press(key);
        harness.run();
        assert_eq!(harness.state().len(), 2, "also without recording");
    }
}

#[test]
fn refuses_what_is_no_shortcut() {
    let cases = [
        (Modifiers::SHIFT, Key::Escape, ShortcutError::EmergencyStop),
        (Modifiers::NONE, Key::Pause, ShortcutError::EmergencyStop),
        (Modifiers::NONE, Key::S, ShortcutError::NeedsModifier),
        (Modifiers::COMMAND, Key::ArrowUp, ShortcutError::UnknownKey),
    ];
    for (modifiers, key, error) in cases {
        let mut harness = recorder(Platform::Windows);
        record(&mut harness, modifiers, key);
        assert_eq!(*harness.state(), [ShortcutInput::Refused(error)], "{key:?}");
    }
}

#[test]
fn a_modifier_alone_is_awaited() {
    let mut harness = recorder(Platform::Windows);
    record(&mut harness, Modifiers::ALT, Key::AltLeft);
    assert_eq!(*harness.state(), []);
    assert_eq!(value(&harness).as_deref(), Some(PROMPT));
}

#[test]
fn leaving_the_field_ends_the_recording() {
    let mut harness = recorder(Platform::Windows);
    record(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(*harness.state(), []);
    assert_eq!(value(&harness).as_deref(), Some("Ctrl+K"));
}
