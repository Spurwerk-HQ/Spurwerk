// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;

use super::*;
use crate::test_plan::with_placeholder;
use crate::test_plan::with_torn_placeholder;

#[test]
fn a_piece_without_its_article_is_found_named_and_moved() {
    let mut harness = shown(Editor::new(with_placeholder()));
    let desk = harness.state();
    let missing = desk.id(1);
    let on_the_way = desk.at(150.0, 0.0);
    harness.get_by_role_and_label(Role::GraphicsObject, "Placeholder 3, G100");
    click(&mut harness, on_the_way, Modifiers::NONE);
    assert_eq!(harness.state().selection.focused(), Some(missing));
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
    harness.run();
    let track = harness.state().editor.project().track();
    let place = track.stand_in(missing).unwrap().place;
    assert!(place.distance(DVec2::new(100.0, 1.0)) < 1e-9, "{place}");
}

#[test]
fn a_placeholder_is_reached_from_its_neighbour() {
    let mut harness = shown(Editor::new(with_placeholder()));
    let desk = harness.state();
    let (first, missing) = (desk.middle(0), desk.id(1));
    click(&mut harness, first, Modifiers::NONE);
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(harness.state().selection.focused(), Some(missing));
}

#[test]
fn a_joint_far_away_has_only_the_dashes_that_are_seen() {
    let mut harness = shown(Editor::new(with_torn_placeholder(9e5)));
    let camera = Camera {
        centre: DVec2::ZERO,
        scale: 1.0,
    };
    harness.state_mut().canvas.camera = Some(camera);
    harness.run();
    let shapes = harness.output().shapes.len();
    assert!(shapes < 1_000, "{shapes}");
}
