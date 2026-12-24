// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Typing the length of drawn track and bending it by its handles.

use eframe::egui::Event;
use spwk_shared_kernel::api::Length;
use spwk_track::api::NewPiece;

use super::*;

fn type_text(harness: &mut Harness<'_, Desk>, text: &str) {
    for sign in text.chars() {
        harness.event(Event::Text(sign.to_string()));
        harness.run();
    }
}

/// The curve of the last piece.
fn last(harness: &Harness<'_, Desk>) -> Curve {
    let track = harness.state().editor.project().track();
    track.pieces().last().unwrap().curves()[0]
}

fn is_long(curve: Curve, millimetres: f64) -> bool {
    (curve.length() - Length::from_millimetres(millimetres)).abs() < Length::from_millimetres(1e-6)
}

#[test]
fn a_length_typed_during_the_drag_is_the_length_of_the_track() {
    let mut harness = shown(three());
    harness.state_mut().canvas.set_tool(Tool::Draw);
    let desk = harness.state();
    let way = [desk.at(100.0, 100.0), desk.at(150.0, 149.0)];
    drag(&mut harness, way, Modifiers::NONE, |harness| {
        type_text(harness, "425");
        harness.key_press(Key::Backspace);
        harness.run();
    });
    assert!(is_long(last(&harness), 42.0));
    let count =
        |harness: &Harness<'_, Desk>| harness.state().editor.project().track().pieces().len();
    assert_eq!(
        count(&harness),
        4,
        "Backspace removes no piece while drawing"
    );

    // The next drag begins without a length.
    let desk = harness.state();
    let way = [desk.at(200.0, 20.0), desk.at(230.0, 20.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    assert!((last(&harness).length().millimetres() - 30.0).abs() < 1.0);
}

/// A selected free straight from (0, 0) to (100, 0).
fn selected_straight() -> Harness<'static, Desk> {
    let curve = Curve::between(DVec2::ZERO, DVec2::new(100.0, 0.0)).unwrap();
    let mut editor = Editor::new(Project::default());
    let layer = editor.project().track().layers()[0].id;
    let pieces = vec![NewPiece::free(curve, layer)];
    let articles = Vec::new();
    editor
        .execute(Command::PlaceMany { articles, pieces })
        .unwrap();
    let mut harness = shown(editor);
    let at = harness.state().at(50.0, 0.0);
    click(&mut harness, at, Modifiers::NONE);
    harness
}

#[test]
fn a_drag_at_the_handle_of_free_track_bends_it_in_one_step() {
    let mut harness = selected_straight();
    let desk = harness.state();
    let way = [desk.at(100.0, 0.0), desk.at(80.0, 30.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    let end = last(&harness).end().position;
    assert!(end.distance(DVec2::new(80.0, 30.0)) < 1.0, "{end}");
    assert!(last(&harness).start().position.length() < 1e-9);
    harness.state_mut().editor.undo().unwrap();
    assert!(is_long(last(&harness), 100.0));
}

#[test]
fn a_drag_between_the_handles_still_moves_the_piece() {
    let mut harness = selected_straight();
    let desk = harness.state();
    let way = [desk.at(50.0, 0.0), desk.at(50.0, 20.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    assert!(is_long(last(&harness), 100.0));
    assert!((last(&harness).start().position.y - 20.0).abs() < 1.0);
}

#[test]
fn a_plan_that_is_only_read_offers_no_handles() {
    let mut harness = selected_straight();
    harness.state_mut().access = PlanAccess::ReadOnly;
    let desk = harness.state();
    let way = [desk.at(100.0, 0.0), desk.at(80.0, 30.0)];
    drag(&mut harness, way, Modifiers::NONE, |_| ());
    assert!(is_long(last(&harness), 100.0));
}
