// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Moving over the plan with the middle button and with two fingers.

use eframe::egui::TouchDeviceId;
use eframe::egui::TouchId;

use super::*;

const MIDDLE: Pos2 = Pos2::new(400.0, 300.0);

#[test]
fn the_middle_button_pushes_the_plan_and_selects_nothing() {
    let mut harness = shown(three());
    let from = harness.state().middle(1);
    let before = harness.state().camera();
    let way = Vec2::new(60.0, -40.0);
    harness.hover_at(from);
    for (pos, pressed) in [(from, true), (from + way, false)] {
        harness.hover_at(pos);
        harness.step();
        harness.event(Event::PointerButton {
            pos,
            button: PointerButton::Middle,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.step();
    }
    harness.run();
    let after = harness.state().camera();
    let expected = before.panned(way);
    assert!(after.centre.distance(expected.centre) < 1e-3, "{after:?}");
    assert!((after.scale - before.scale).abs() < 1e-9);
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn a_pinch_on_the_touchpad_zooms_at_the_pointer() {
    let mut harness = shown(three());
    let at = harness.state().middle(2);
    let before = harness.state().camera();
    harness.hover_at(at);
    harness.step();
    harness.event(Event::Zoom(1.5));
    harness.run();
    let after = harness.state().camera();
    assert!((after.scale / before.scale - 1.5).abs() < 1e-3);
    assert!(harness.state().middle(2).distance(at) < 0.5);
}

#[test]
fn two_fingers_on_the_screen_push_and_zoom() {
    let mut harness = shown(three());
    let before = harness.state().camera();
    let touch = |harness: &mut Harness<'_, Desk>, phase, apart: f32| {
        for (finger, side) in [(0, -1.0), (1, 1.0)] {
            harness.event(Event::Touch {
                device_id: TouchDeviceId(1),
                id: TouchId(finger),
                phase,
                pos: MIDDLE + Vec2::new(side * apart / 2.0, 0.0),
                force: None,
            });
        }
        harness.step();
    };
    harness.hover_at(MIDDLE);
    touch(&mut harness, TouchPhase::Start, 100.0);
    touch(&mut harness, TouchPhase::Move, 150.0);
    touch(&mut harness, TouchPhase::Move, 200.0);
    touch(&mut harness, TouchPhase::End, 200.0);
    harness.run();
    let after = harness.state().camera();
    assert!((after.scale / before.scale - 2.0).abs() < 0.05, "{after:?}");
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn a_moving_plan_describes_the_focused_piece_and_a_resting_one_all() {
    let mut harness = shown(three());
    harness.key_press(Key::Tab);
    harness.run();
    let described = |harness: &Harness<'_, Desk>| {
        let canvas = harness.get_by_label("Plan, layer 1");
        let nodes = canvas.children_recursive();
        let roles = nodes.map(|node| node.accesskit_node().role());
        roles.filter(|role| *role == Role::GraphicsObject).count()
    };
    assert_eq!(described(&harness), 3);
    harness.hover_at(MIDDLE);
    for _ in 0..3 {
        harness.event(Event::Zoom(1.01));
        harness.step();
        assert_eq!(described(&harness), 1);
    }
    harness.run();
    assert_eq!(described(&harness), 3);
}

#[test]
fn hidden_dots_are_not_drawn() {
    let mut grid = GridView::default();
    assert_eq!(grid.dots, GridDots::Shown);
    grid.toggle_dots();
    assert_eq!(grid.dots, GridDots::Hidden);
    assert_eq!((Grid::HIDDEN.minor, Grid::HIDDEN.major), (None, None));
}
