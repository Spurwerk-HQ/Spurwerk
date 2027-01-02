// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Measuring with the ruler and the protractor.

use eframe::egui::accesskit::Live;

use super::*;
use crate::measurement::Instrument;

fn measuring(instrument: Instrument) -> Harness<'static, Desk> {
    let mut harness = shown(three());
    harness.key_press(Key::Tab);
    harness.run();
    let canvas = &mut harness.state_mut().canvas;
    canvas.set_tool(Tool::Measure(instrument));
    harness.run();
    harness
}

fn point_at(harness: &mut Harness<'_, Desk>, x: f64, y: f64) {
    let at = harness.state().at(x, y);
    click(harness, at, Modifiers::NONE);
}

#[test]
fn a_drag_of_the_ruler_measures_and_changes_nothing() {
    let mut harness = measuring(Instrument::Ruler);
    let desk = harness.state();
    let way = [desk.at(100.0, 1.0), desk.at(101.0, 200.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    // Both ends snap to the free ends of the straights.
    harness.get_by_label("200\u{a0}mm at 90.0°: right 0\u{a0}mm, up 200\u{a0}mm");
    assert_eq!(harness.state().requests.len(), 0);
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn three_clicks_measure_an_angle_and_the_next_begins_anew() {
    let mut harness = measuring(Instrument::Protractor);
    for (x, y) in [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0)] {
        point_at(&mut harness, x, y);
    }
    harness.get_by_label("Angle: 45.0°");
    point_at(&mut harness, 0.0, 100.0);
    assert!(harness.query_by_label("Angle: 45.0°").is_none());
}

#[test]
fn the_keyboard_measures_from_end_to_end_and_escape_goes_back() {
    let mut harness = measuring(Instrument::Ruler);
    // The measurement begins at the last free end of the focused straight.
    harness.get_by_label("X 100\u{a0}mm, Y 0\u{a0}mm");
    harness.key_press(Key::Enter);
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowRight);
    harness.run();
    let status = harness.get_by_label("100\u{a0}mm at 89.4°: right 1\u{a0}mm, up 100\u{a0}mm");
    assert_eq!(status.accesskit_node().live(), Live::Polite);
    harness.key_press(Key::Escape);
    harness.run();
    let tool = harness.state().canvas.tool();
    assert_eq!(tool, Tool::Measure(Instrument::Ruler));
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().canvas.tool(), Tool::Select);
    assert!(harness.state().canvas.measurement.is_none());
}

#[test]
fn the_label_stays_in_the_view() {
    let mut harness = measuring(Instrument::Ruler);
    let view = Rect::from_min_size(Pos2::ZERO, SIZE);
    for corner in [view.right_bottom(), view.left_top()] {
        click(
            &mut harness,
            corner.lerp(view.center(), 0.02),
            Modifiers::ALT,
        );
        harness.hover_at(corner.lerp(view.center(), 0.01));
        harness.run();
        let label = harness.get_by_role(Role::Status).rect();
        assert!(view.contains_rect(label), "{corner}: {label}");
    }
}

#[test]
fn a_plan_that_can_only_be_read_can_be_measured() {
    let mut harness = measuring(Instrument::Ruler);
    harness.state_mut().access = PlanAccess::ReadOnly;
    harness.run();
    for (x, y) in [(0.0, 0.0), (100.0, 0.0)] {
        point_at(&mut harness, x, y);
    }
    harness.get_by_label("100\u{a0}mm at 0.0°: right 100\u{a0}mm, up 0\u{a0}mm");
}

/// Two straights in a line and one apart.
fn on_the_track() -> Harness<'static, Desk> {
    let mut harness = shown(editor_with(vec![
        straight(0.0, 0.0),
        straight(100.0, 0.0),
        straight(0.0, 100.0),
    ]));
    harness.key_press(Key::Tab);
    harness.run();
    let tool = Tool::Measure(Instrument::TrackWay);
    harness.state_mut().canvas.set_tool(tool);
    harness.run();
    harness
}

#[test]
fn the_way_along_the_track_is_measured_between_any_two_points() {
    let mut harness = on_the_track();
    point_at(&mut harness, 30.0, 2.0);
    point_at(&mut harness, 150.0, -1.0);
    let label = harness.get_by_role(Role::Status);
    let label = label.accesskit_node().label().unwrap();
    let length = label.strip_suffix("\u{a0}mm along the track").unwrap();
    let length: f64 = length.parse().unwrap();
    assert!((length - 120.0).abs() < 1.0, "{label}");
    assert_eq!(harness.state().requests.len(), 0);

    point_at(&mut harness, 30.0, 2.0);
    point_at(&mut harness, 30.0, 99.0);
    harness.get_by_label("No way along the track");
}

#[test]
fn the_keyboard_measures_along_the_track_from_joint_to_joint() {
    let mut harness = on_the_track();
    let press = |harness: &mut Harness<'_, Desk>, modifiers, key| {
        harness.key_press_modifiers(modifiers, key);
        harness.run();
    };
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    harness.get_by_label("100\u{a0}mm along the track");
    press(&mut harness, Modifiers::ALT, Key::ArrowRight);
    harness.get_by_label("99\u{a0}mm along the track");
    // Beside the track there is no place to go to.
    press(&mut harness, Modifiers::ALT, Key::ArrowUp);
    harness.get_by_label("99\u{a0}mm along the track");
}
