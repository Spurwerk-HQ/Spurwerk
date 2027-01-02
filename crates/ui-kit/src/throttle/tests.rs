// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::MouseWheelSource;
use eframe::egui::MouseWheelUnit;
use eframe::egui::TouchPhase;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit;

const TEXTS: ThrottleTexts<'static> = ThrottleTexts {
    name: "Locomotive 3",
    speed: "Speed",
    readout: "40 %",
    step: "Step 50 of 126",
    speed_value: "40 %, step 50 of 126",
    direction: "Direction",
    directions: ["Reverse", "Forward"],
    stop: "Stop",
    functions: "Functions",
    let_go: "Let go",
    let_go_hint: None,
    announcement: "",
};

const DRIVING: ThrottleState = ThrottleState {
    control: ThrottleControl::Full,
    speed: 50,
    last_speed: 126,
    direction: Some(ThrottleDirection::Forward),
};

/// What the user asked for, in its order.
type Inputs = Vec<ThrottleInput>;

fn functions() -> Vec<ThrottleFunction> {
    let states = [Some(Marked::Yes), Some(Marked::No), Some(Marked::No), None];
    let functions = states.into_iter().enumerate();
    let functions = functions.map(|(number, state)| ThrottleFunction {
        label: format!("F{number}"),
        state,
    });
    functions.collect()
}

fn harness(state: ThrottleState) -> Harness<'static, Inputs> {
    let functions = functions();
    test_kit::harness(Platform::Windows, Vec::new(), move |ui, kit, inputs| {
        Button::new("before", "Before").show(ui, kit);
        card::show_cards(ui, kit, 1, |ui, _| {
            let throttle = Throttle::new("throttle", TEXTS, state, &functions);
            inputs.extend(throttle.show(ui, kit));
        });
    })
}

/// What pressing `key` asks for.
fn press(harness: &mut Harness<'_, Inputs>, key: Key) -> Inputs {
    harness.key_press(key);
    harness.run();
    std::mem::take(harness.state_mut())
}

fn focus(harness: &mut Harness<'_, Inputs>, role: Role, name: &str) {
    harness.get_by_role_and_label(role, name).focus();
    harness.run();
}

#[test]
fn the_keys_drive_from_everywhere_in_the_throttle() {
    use ThrottleInput as Input;
    let mut harness = harness(DRIVING);
    for (role, name) in [
        (Role::Slider, "Speed"),
        (Role::RadioButton, "Forward"),
        (Role::Button, "Stop"),
        (Role::Button, "F1"),
        (Role::Button, "Let go"),
    ] {
        focus(&mut harness, role, name);
        for (key, expected) in [
            (Key::ArrowUp, Some(Input::Speed(51))),
            (Key::ArrowDown, Some(Input::Speed(49))),
            (Key::PageUp, Some(Input::Speed(63))),
            (Key::PageDown, Some(Input::Speed(37))),
            (Key::Home, Some(Input::Speed(0))),
            (Key::End, None),
            (
                Key::ArrowLeft,
                Some(Input::Turn(ThrottleDirection::Reverse)),
            ),
            (Key::ArrowRight, None),
            (Key::Num2, Some(Input::Function(2))),
            (Key::Num9, None),
        ] {
            let inputs = press(&mut harness, key);
            assert_eq!(inputs, expected.into_iter().collect::<Vec<_>>(), "{key:?}");
            assert_eq!(test_kit::focused(&harness).as_deref(), Some(name));
        }
    }
}

#[test]
fn the_space_bar_stops_except_on_a_button_of_its_own() {
    let mut harness = harness(DRIVING);
    for (role, name, expected) in [
        (Role::Slider, "Speed", ThrottleInput::Stop),
        (Role::RadioButton, "Forward", ThrottleInput::Stop),
        (Role::Button, "Stop", ThrottleInput::Stop),
        (Role::Button, "F1", ThrottleInput::Function(1)),
        (Role::Button, "Let go", ThrottleInput::LetGo),
    ] {
        focus(&mut harness, role, name);
        assert_eq!(press(&mut harness, Key::Space), [expected], "{name}");
    }
}

#[test]
fn the_keys_do_nothing_while_the_focus_is_elsewhere() {
    let mut harness = harness(DRIVING);
    focus(&mut harness, Role::Button, "Before");
    for key in [Key::ArrowUp, Key::PageUp, Key::Space, Key::Num1] {
        focus(&mut harness, Role::Button, "Before");
        assert_eq!(press(&mut harness, key), []);
    }
}

#[test]
fn a_locomotive_that_nobody_knows_about_can_only_be_stopped() {
    for (control, expected) in [
        (ThrottleControl::StopOnly, vec![ThrottleInput::Stop]),
        (ThrottleControl::None, vec![]),
    ] {
        let mut harness = harness(ThrottleState {
            control,
            direction: None,
            ..DRIVING
        });
        for (role, name) in [
            (Role::Slider, "Speed"),
            (Role::RadioButton, "Reverse"),
            (Role::Button, "F1"),
        ] {
            let node = harness.get_by_role_and_label(role, name);
            assert!(node.accesskit_node().is_disabled(), "{name}");
        }
        focus(&mut harness, Role::Button, "Let go");
        assert_eq!(press(&mut harness, Key::ArrowUp), []);
        assert_eq!(press(&mut harness, Key::Num1), []);
        harness.get_by_label("Stop").click();
        harness.run();
        assert_eq!(*harness.state(), expected);
    }
}

#[test]
fn the_wheel_drives_only_over_the_speed_control_of_a_throttle_with_the_focus() {
    let mut harness = harness(DRIVING);
    let turn = |harness: &mut Harness<'_, Inputs>, lines: f32| {
        let speed = harness.get_by_role_and_label(Role::Slider, "Speed").rect();
        harness.hover_at(speed.center());
        harness.run();
        harness.event(Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, lines),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        });
        harness.run();
        std::mem::take(harness.state_mut())
    };
    focus(&mut harness, Role::Button, "Before");
    assert_eq!(turn(&mut harness, 1.0), []);
    focus(&mut harness, Role::Button, "Stop");
    assert_eq!(turn(&mut harness, 2.0), [ThrottleInput::Speed(52)]);
    assert_eq!(turn(&mut harness, -0.5), []);
    assert_eq!(turn(&mut harness, -0.5), [ThrottleInput::Speed(49)]);
}

#[test]
fn assistive_technology_reads_the_locomotive_with_its_speed_and_functions() {
    let harness = harness(DRIVING);
    harness.get_by_role_and_label(Role::Group, "Locomotive 3");
    harness.get_by_role_and_label(Role::Group, "Functions");
    let speed = harness.get_by_role_and_label(Role::Slider, "Speed");
    let speed = speed.accesskit_node();
    assert_eq!(speed.value().as_deref(), Some("40 %, step 50 of 126"));
    assert_eq!(speed.numeric_value(), Some(50.0));
    for (role, name, expected) in [
        (Role::RadioButton, "Reverse", Toggled::False),
        (Role::RadioButton, "Forward", Toggled::True),
        (Role::Button, "F0", Toggled::True),
        (Role::Button, "F1", Toggled::False),
    ] {
        let node = harness.get_by_role_and_label(role, name);
        assert_eq!(node.accesskit_node().toggled(), Some(expected), "{name}");
    }
}

#[test]
fn narrow_cards_stack_the_speed_and_stop_without_losing_touch_clearance() {
    let harness = test_kit::harness_with(test_kit::touch_kit(), (), |ui, kit, ()| {
        ui.set_width(96.0);
        let throttle = Throttle::new("throttle", TEXTS, DRIVING, &[]);
        let _ = throttle.show(ui, kit);
    });
    let speed = harness.get_by_role_and_label(Role::Slider, "Speed").rect();
    let stop = harness.get_by_role_and_label(Role::Button, "Stop").rect();
    assert!(
        speed.width() >= 48.0 && stop.width() >= 48.0,
        "{speed:?} {stop:?}"
    );
    let direction = harness
        .get_by_role_and_label(Role::RadioGroup, "Direction")
        .rect();
    assert_eq!(stop.left(), speed.left(), "{speed:?} {stop:?}");
    assert_eq!(direction.left(), speed.left(), "{speed:?} {direction:?}");
    assert!(speed.bottom() + 12.0 <= stop.top(), "{speed:?} {stop:?}");
}
