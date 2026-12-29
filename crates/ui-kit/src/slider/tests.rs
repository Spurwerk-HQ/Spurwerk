// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::PointerButton;
use eframe::egui::Pos2;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit;

const STEPS: RangeInclusive<f64> = 0.0..=126.0;

fn harness(line: SliderLine) -> Harness<'static, f64> {
    test_kit::harness(Platform::Windows, 50.0, move |ui, kit, speed| {
        let text = format!("step {speed}");
        let slider = Slider::new("speed", "Speed", &text).range(STEPS, 1.0);
        *speed = slider.line(line).show(ui, kit, *speed).unwrap_or(*speed);
    })
}

#[track_caller]
fn assert_speed(harness: &Harness<'_, f64>, expected: f64) {
    let speed = *harness.state();
    assert!((speed - expected).abs() < 1e-9, "{speed} is not {expected}");
}

#[test]
fn the_keys_go_a_step_a_tenth_and_to_the_ends() {
    let mut harness = harness(SliderLine::Horizontal);
    harness.key_press(Key::Tab);
    harness.run();
    for (key, speed) in [
        (Key::ArrowUp, 51.0),
        (Key::ArrowRight, 52.0),
        (Key::ArrowDown, 51.0),
        (Key::ArrowLeft, 50.0),
        (Key::PageUp, 63.0),
        (Key::PageDown, 50.0),
        (Key::End, 126.0),
        (Key::ArrowUp, 126.0),
        (Key::Home, 0.0),
    ] {
        harness.key_press(key);
        harness.run();
        assert_speed(&harness, speed);
    }
}

#[test]
fn a_click_on_the_track_goes_no_further_than_a_tenth() {
    for line in [SliderLine::Horizontal, SliderLine::Vertical] {
        let mut harness = harness(line);
        let place = harness.get_by_role(Role::Slider).rect();
        let end = match line {
            SliderLine::Horizontal => place.right_center() - vec2(2.0, 0.0),
            SliderLine::Vertical => place.center_top() + vec2(0.0, 2.0),
        };
        harness.hover_at(end);
        harness.run();
        for pressed in [true, false] {
            harness.event(eframe::egui::Event::PointerButton {
                pos: end,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            harness.run();
        }
        assert_speed(&harness, 63.0);
    }
}

/// Moves the pointer from one place to another while it is pressed.
fn drag(harness: &mut Harness<'_, f64>, from: Pos2, to: Pos2) {
    harness.hover_at(from);
    harness.run();
    harness.drag_at(from);
    harness.run();
    for share in [0.5, 1.0] {
        harness.hover_at(from.lerp(to, share));
        harness.run();
    }
    harness.drop_at(to);
    harness.run();
}

#[test]
fn the_thumb_follows_the_pointer_to_the_end() {
    let mut harness = harness(SliderLine::Vertical);
    let place = harness.get_by_role(Role::Slider).rect();
    let up = place.height() * (0.5 - 50.0 / 126.0);
    let thumb = place.center() + vec2(0.0, up);
    drag(&mut harness, thumb, place.center_top());
    assert_speed(&harness, 126.0);
}

#[test]
fn a_drag_that_begins_beside_the_thumb_moves_nothing() {
    let mut harness = harness(SliderLine::Vertical);
    let place = harness.get_by_role(Role::Slider).rect();
    drag(&mut harness, place.center_bottom(), place.center_top());
    assert_speed(&harness, 50.0);
}

#[test]
fn assistive_technology_reads_the_value_with_its_unit() {
    let harness = harness(SliderLine::Vertical);
    let slider = harness.get_by_role_and_label(Role::Slider, "Speed");
    let node = slider.accesskit_node();
    assert_eq!(node.value().as_deref(), Some("step 50"));
    assert_eq!(node.numeric_value(), Some(50.0));
    assert_eq!(node.max_numeric_value(), Some(126.0));
}
