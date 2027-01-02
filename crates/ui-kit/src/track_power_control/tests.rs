// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::dialog::Dialog;
use crate::platform::Platform;
use crate::safety_row::SafetyPlaces;
use crate::safety_row::show_safety_row;
use crate::test_kit::harness;

/// What a test shows and counts.
struct Shown {
    state: PowerState,
    urgency: Urgency,
    max_width: f32,
    has_dialog: bool,
    presses: usize,
}

fn shown(state: PowerState) -> Shown {
    Shown {
        state,
        urgency: Urgency::Polite,
        max_width: f32::INFINITY,
        has_dialog: false,
        presses: 0,
    }
}

fn label(state: PowerState) -> PowerLabel {
    let short = match state {
        PowerState::Off => "Off",
        PowerState::On => "On",
        PowerState::SwitchingOn => "Switching on",
        PowerState::SwitchingOff => "Switching off",
        PowerState::PartlyOn => "Partly on",
        PowerState::Unknown => "Unknown",
    };
    PowerLabel {
        full: format!("Power: {short}"),
        short: short.to_owned(),
        compact: short.to_owned(),
    }
}

fn open(shown: Shown) -> Harness<'static, Shown> {
    harness(Platform::Windows, shown, |ui, kit, shown| {
        show_safety_row(ui, kit, SafetyPlaces::Beside, |ui| {
            let control = TrackPowerControl::new("Track power", shown.state);
            let control = control.urgency(shown.urgency);
            if control.show(ui, kit, shown.max_width, label).clicked() {
                shown.presses += 1;
            }
        });
        if shown.has_dialog {
            let _outcome = Dialog::<()>::new("dialog", "Question", "Cancel").show(ui, kit, |_| {});
        }
    })
}

#[test]
fn tells_its_name_what_is_reported_and_its_state() {
    for (state, toggled) in [
        (PowerState::Off, Toggled::False),
        (PowerState::On, Toggled::True),
        (PowerState::SwitchingOn, Toggled::False),
        (PowerState::SwitchingOff, Toggled::True),
        (PowerState::PartlyOn, Toggled::Mixed),
        (PowerState::Unknown, Toggled::Mixed),
    ] {
        let harness = open(shown(state));
        let control = harness.get_by_role_and_label(Role::Button, "Track power");
        assert_eq!(control.accesskit_node().toggled(), Some(toggled));
        assert_eq!(control.rect().height(), 48.0);
        let full = label(state).full;
        let text = harness.get_by_value(&full);
        assert_eq!(text.accesskit_node().live(), Live::Polite, "{state:?}");
    }
}

#[test]
fn reads_an_unexpected_state_at_once() {
    let mut harness = open(shown(PowerState::On));
    harness.state_mut().urgency = Urgency::Assertive;
    harness.state_mut().state = PowerState::Off;
    harness.run();
    let text = harness.get_by_value("Power: Off");
    assert_eq!(text.accesskit_node().live(), Live::Assertive);
}

#[test]
fn is_as_wide_in_every_state_and_shorter_where_the_window_is() {
    let width = |state, max_width| {
        let mut harness = open(Shown {
            max_width,
            ..shown(state)
        });
        harness.run();
        harness.get_by_label("Track power").rect().width()
    };
    let full = width(PowerState::Off, f32::INFINITY);
    let short = width(PowerState::Off, 0.0);
    assert!(short < full, "{short} {full}");
    for state in PowerState::ALL {
        assert_eq!(width(state, f32::INFINITY), full);
        assert_eq!(width(state, 0.0), short);
    }
}

#[test]
fn answers_the_pointer_and_the_keyboard_also_beside_a_dialog() {
    for has_dialog in [false, true] {
        let mut harness = open(Shown {
            has_dialog,
            ..shown(PowerState::Off)
        });
        harness.run();
        harness.get_by_label("Track power").click();
        harness.run();
        assert_eq!(harness.state().presses, 1, "dialog: {has_dialog}");
        assert!(harness.get_by_label("Track power").is_focused());
        harness.key_press(Key::Space);
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(harness.state().presses, 3, "dialog: {has_dialog}");
    }
}
