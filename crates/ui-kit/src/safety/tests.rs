// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Modifiers;
use eframe::egui::Pos2;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit;

const LABEL: &str = "Emergency stop";

/// Counts how often the control was pressed.
fn stop() -> Harness<'static, u32> {
    test_kit::harness(Platform::Windows, 0, |ui, kit, pressed| {
        let control = StopControl::new("stop", LABEL, StopState::Idle);
        if let Some(StopPressed) = control.show(ui, kit) {
            *pressed += 1;
        }
    })
}

fn button(harness: &Harness<'_, u32>, pos: Pos2, pressed: bool) {
    harness.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
}

#[test]
fn the_stop_acts_when_the_pointer_goes_down_and_only_then() {
    let mut harness = stop();
    let place = harness.get_by_label(LABEL).rect().center();
    harness.hover_at(place);
    harness.run();
    button(&harness, place, true);
    harness.run();
    assert_eq!(*harness.state(), 1);
    button(&harness, place, false);
    harness.run();
    assert_eq!(*harness.state(), 1);
}

#[test]
fn the_stop_acts_when_a_key_goes_down_but_not_while_it_repeats() {
    let mut harness = stop();
    harness.key_press(Key::Tab);
    harness.run();
    for (count, key) in [(1, Key::Space), (2, Key::Enter)] {
        for repeat in [false, true] {
            harness.event(Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat,
                modifiers: Modifiers::NONE,
            });
            harness.run();
            assert_eq!(*harness.state(), count);
        }
    }
}

#[test]
fn assistive_technology_can_press_the_stop() {
    let mut harness = stop();
    harness.get_by_label(LABEL).click_accesskit();
    harness.run();
    assert_eq!(*harness.state(), 1);
}

#[test]
fn the_stop_is_available_where_everything_else_is_not() {
    let harness = test_kit::harness(Platform::Windows, (), |ui, kit, ()| {
        let control = StopControl::new("stop", LABEL, StopState::Triggered);
        let _pressed = control.show(ui, kit);
    });
    let node = harness.get_by_role_and_label(Role::Button, LABEL);
    assert!(!node.accesskit_node().is_disabled());
    let size = node.rect().size();
    assert!(size.x >= STOP_WIDTH * size.y, "{size}");
}

#[test]
fn track_power_keeps_its_name_and_width_and_says_its_state() {
    let labels = TrackPowerLabels {
        off: "Track power off",
        on: "Track power on",
        switching_on: "Switching track power on…",
        partly_on: "Track power partly on",
        unknown: "Track power unknown",
    };
    let states = [
        (TrackPower::Off, Some(Toggled::False)),
        (TrackPower::On, Some(Toggled::True)),
        (TrackPower::SwitchingOn, Some(Toggled::False)),
        (TrackPower::PartlyOn, Some(Toggled::Mixed)),
        (TrackPower::Unknown, None),
    ];
    let widths = states.map(|(state, toggled)| {
        let harness = test_kit::harness(Platform::Windows, (), move |ui, kit, ()| {
            TrackPowerControl::new("power", "Track power", labels, state).show(ui, kit);
        });
        let node = harness.get_by_role_and_label(Role::Button, "Track power");
        let width = node.rect().width();
        let node = node.accesskit_node();
        assert_eq!(node.toggled(), toggled, "{state:?}");
        assert_eq!(node.description().as_deref(), Some(labels.of(state)));
        width
    });
    assert!(widths.iter().all(|width| (width - widths[0]).abs() < 0.1));
}
