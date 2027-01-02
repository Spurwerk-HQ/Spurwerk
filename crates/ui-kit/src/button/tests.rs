// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit;
use crate::test_kit::harness;

/// How often each of the two buttons was activated.
#[derive(Default)]
struct Presses {
    save: usize,
    delete: usize,
}

fn buttons(delete_enabled: bool) -> Harness<'static, Presses> {
    buttons_with(test_kit::kit(Platform::Windows), delete_enabled)
}

fn buttons_with(kit: Kit, delete_enabled: bool) -> Harness<'static, Presses> {
    test_kit::harness_with(kit, Presses::default(), move |ui, kit, presses| {
        let save = Button::new("save", "Save")
            .variant(ButtonVariant::Primary)
            .shortcut("Ctrl+S");
        if save.show(ui, kit).clicked() {
            presses.save += 1;
        }
        ui.add_enabled_ui(delete_enabled, |ui| {
            let delete = Button::new("delete", "Delete").variant(ButtonVariant::Destructive);
            if delete.show(ui, kit).clicked() {
                presses.delete += 1;
            }
        });
    })
}

#[test]
fn tells_its_name_role_state_and_shortcut() {
    let harness = buttons(false);
    let save = harness.get_by_label("Save");
    assert_eq!(save.accesskit_node().role(), Role::Button);
    assert_eq!(
        save.accesskit_node().data().keyboard_shortcut(),
        Some("Ctrl+S")
    );
    assert!(!save.accesskit_node().is_disabled());
    assert!(
        harness
            .get_by_label("Delete")
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn takes_the_focus_in_order_and_answers_enter_and_space() {
    let mut harness = buttons(true);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Save").is_focused());
    harness.key_press(Key::Enter);
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(harness.state().save, 2);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Delete").is_focused());
    assert_eq!(harness.state().delete, 0);
}

#[test]
fn keeps_the_focus_after_a_click() {
    let mut harness = buttons(true);
    harness.get_by_label("Save").click();
    harness.run();
    assert_eq!(harness.state().save, 1);
    assert!(harness.get_by_label("Save").is_focused());
}

#[test]
fn an_unavailable_button_neither_answers_nor_takes_the_focus() {
    let mut harness = buttons(false);
    harness.get_by_label("Delete").click();
    harness.run();
    assert_eq!(harness.state().delete, 0);
    for _ in 0..2 {
        harness.key_press(Key::Tab);
        harness.run();
        assert!(!harness.get_by_label("Delete").is_focused());
    }
}

#[test]
fn is_as_high_as_a_control() {
    let desktop = buttons(true);
    let touch = buttons_with(test_kit::touch_kit(), true);
    assert_eq!(desktop.get_by_label("Save").rect().height(), 36.0);
    assert_eq!(touch.get_by_label("Save").rect().height(), 48.0);
}

#[test]
fn shows_the_focus_ring_only_after_the_keyboard() {
    let mut harness = buttons(true);
    harness.get_by_label("Save").click();
    harness.run();
    assert!(!focus::is_visible(&harness.ctx));
    harness.key_press(Key::Tab);
    harness.run();
    assert!(focus::is_visible(&harness.ctx));
}

#[test]
fn each_variant_has_a_look_of_its_own() {
    let looks = [
        ButtonVariant::Standard,
        ButtonVariant::Primary,
        ButtonVariant::Destructive,
    ]
    .map(|variant| {
        Button::new("key", "Label")
            .variant(variant)
            .face(Condition::Rest)
    });
    assert_ne!(looks[0], looks[1]);
    assert_ne!(looks[0], looks[2]);
    assert_ne!(looks[1], looks[2]);
}

#[test]
fn the_action_row_respects_the_width_of_each_caption() {
    let mut window = harness(Platform::Windows, (), |ui, kit, ()| {
        let row = [
            Button::new("one", "Standard"),
            Button::new("two", "Primary").variant(ButtonVariant::Primary),
            Button::new("three", "Delete").variant(ButtonVariant::Destructive),
            Button::new("four", "Close"),
        ];
        let measured = row.map(|button| button.action_width(ui, kit));
        ui.horizontal(|ui| {
            let gaps = ui.spacing().item_spacing.x * 3.0;
            ui.set_width(measured.iter().sum::<f32>() + gaps);
            let actual = row.map(|button| button.show(ui, kit).rect.width());
            for (bound, width) in measured.into_iter().zip(actual) {
                assert!(width <= bound, "{width} exceeds {bound}");
            }
        });
    });
    window.run();
}

#[test]
fn the_default_command_uses_the_shared_action() {
    let mut app = harness(Platform::Windows, 0, |ui, kit, count| {
        let button = Button::new("save", "Save")
            .variant(ButtonVariant::Primary)
            .answers_enter()
            .shortcut("Ctrl+S");
        assert!(button.action(ui, kit).is_some());
        if button.show(ui, kit).clicked() {
            *count += 1;
        }
    });
    let save = app.get_by_role_and_label(Role::DefaultButton, "Save");
    assert_eq!(
        save.accesskit_node().data().keyboard_shortcut(),
        Some("Ctrl+S")
    );
    save.focus();
    app.run();
    app.key_press(Key::Enter);
    app.run();
    assert_eq!(*app.state(), 1);
}
