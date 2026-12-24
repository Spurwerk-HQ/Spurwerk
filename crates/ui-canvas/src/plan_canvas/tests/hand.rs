// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Placing the piece in hand.

use eframe::egui::accesskit::ActionRequest;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::TreeId;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Length;
use spwk_track::api::TrackDistances;

use super::*;
use crate::test_plan::curve_article;
use crate::test_plan::straight_article;
use crate::test_plan::turnout_article;

/// Those of a system with straights 60 mm apart and curves of 200 and 260 mm.
fn distances() -> TrackDistances {
    let mm = Length::from_millimetres;
    TrackDistances::new(Some(mm(60.0)), [mm(200.0), mm(260.0)])
}

/// The canvas with the focus and a curve in hand.
fn holding(editor: Editor) -> Harness<'static, Desk> {
    let mut harness = shown(editor);
    harness.key_press(Key::Tab);
    harness.run();
    harness
        .state_mut()
        .canvas
        .take(curve_article(), distances());
    harness.run();
    harness
}

fn count(harness: &Harness<'_, Desk>) -> usize {
    harness.state().editor.project().track().pieces().count()
}

fn joints(harness: &Harness<'_, Desk>) -> usize {
    let track = harness.state().editor.project().track();
    track.connections().count()
}

/// The direction at the far end of the last piece.
fn last_direction(harness: &Harness<'_, Desk>) -> f64 {
    let track = harness.state().editor.project().track();
    let last = track.pieces().last().unwrap();
    last.curves()[0].end().direction.normalised().degrees()
}

#[test]
fn enter_places_piece_after_piece_at_the_free_end() {
    let mut harness = holding(editor_with(vec![straight(0.0, 0.0)]));
    harness.get_by_label("B200 at Straight 2: turned 0.0°, gap 0\u{a0}mm");
    for placed in 1..=3 {
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!((count(&harness), joints(&harness)), (1 + placed, placed));
    }
    assert!((last_direction(&harness) - 90.0).abs() < 1e-6);
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().canvas.in_hand().is_none());
}

#[test]
fn a_turn_lets_the_other_end_lead_or_turns_a_free_piece() {
    let mut harness = holding(editor_with(vec![straight(0.0, 0.0)]));
    harness.state_mut().canvas.turn_in_hand(Side::Left);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    let track = harness.state().editor.project().track();
    let end = track.pieces().last().unwrap().curves()[0].start();
    assert!(end.position.y < 0.0, "the curve goes to the right");

    let mut harness = holding(Editor::new(Project::default()));
    harness.state_mut().canvas.turn_in_hand(Side::Right);
    harness.run();
    harness.get_by_label("B200: turned -15.0°");
}

#[test]
fn the_arrows_go_from_end_to_end_and_alt_moves_freely() {
    let mut harness = holding(three());
    harness.get_by_label_contains("B200 at Straight 2");
    harness.key_press(Key::ArrowUp);
    harness.run();
    harness.get_by_label_contains("B200 at Straight 3");
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowRight);
    harness.run();
    harness.get_by_label("B200: turned 0.0°");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!((count(&harness), joints(&harness)), (4, 0));
}

#[test]
fn a_click_places_at_the_pointer_and_snaps_when_near() {
    let mut harness = holding(three());
    let near = harness.state().at(103.0, 102.0);
    click(&mut harness, near, Modifiers::NONE);
    assert_eq!((count(&harness), joints(&harness)), (4, 1));
    let far = harness.state().at(200.0, 40.0);
    click(&mut harness, far, Modifiers::NONE);
    assert_eq!((count(&harness), joints(&harness)), (5, 1));
    // Nothing on the plan is selected while a piece is in hand.
    assert_eq!(selected(&harness), Vec::<usize>::new());
}

#[test]
fn a_plan_that_takes_no_track_drops_the_piece() {
    let mut harness = holding(three());
    harness.state_mut().access = PlanAccess::ReadOnly;
    harness.run();
    assert!(harness.state().canvas.in_hand().is_none());
}

#[test]
fn assistive_technology_hears_the_piece_and_joins_it_to_an_end() {
    let mut harness = holding(three());
    let status = harness.get_by_label_contains("B200 at Straight 2");
    assert_eq!(status.accesskit_node().live(), Live::Polite);
    let ends: Vec<_> = harness
        .get_all_by_label_contains("Free end of Straight 4")
        .map(|node| node.accesskit_node().locate())
        .collect();
    let (target_node, target_tree) = ends[0];
    assert_eq!((ends.len(), target_tree), (2, TreeId::ROOT));
    harness.event(Event::AccessKitActionRequest(ActionRequest {
        action: eframe::egui::accesskit::Action::Click,
        target_tree,
        target_node,
        data: None,
    }));
    harness.run();
    harness.get_by_label_contains("B200 at Straight 4");
}

/// The canvas with a turnout in hand and a line of two straights.
fn turnout_over_a_line() -> Harness<'static, Desk> {
    let line = vec![straight(0.0, 0.0), straight(100.0, 0.0)];
    let mut harness = holding(editor_with(line));
    harness
        .state_mut()
        .canvas
        .take(turnout_article(), distances());
    harness.run();
    harness
}

#[test]
fn a_turnout_over_a_straight_line_fits_into_it() {
    let mut harness = turnout_over_a_line();
    let over = harness.state().at(60.0, 3.0);
    harness.hover_at(over);
    harness.run();
    harness.get_by_label("WL fits into Straight 2: turned 180.0°");
    click(&mut harness, over, Modifiers::NONE);
    let requests = &harness.state().requests;
    let Some(PlanRequest::FitIn {
        placement, line, ..
    }) = requests.last()
    else {
        panic!("{requests:?}");
    };
    assert_eq!(*line, harness.state().id(0));
    assert!(placement.offset().y.abs() < 1e-6);
    assert_eq!(count(&harness), 2);
}

#[test]
fn alt_lays_a_turnout_over_a_line_without_fitting_it_in() {
    let mut harness = turnout_over_a_line();
    let over = harness.state().at(60.0, 3.0);
    click(&mut harness, over, Modifiers::ALT);
    assert_eq!((count(&harness), joints(&harness)), (3, 1));
}

#[test]
fn the_arrows_bring_a_turnout_to_the_joints_of_a_line() {
    let mut harness = turnout_over_a_line();
    harness.get_by_label_contains("WL at Straight 2");
    harness.key_press(Key::ArrowRight);
    harness.run();
    harness.get_by_label_contains("WL fits into Straight");
    harness.key_press(Key::Enter);
    harness.run();
    let last = harness.state().requests.last();
    assert!(matches!(last, Some(PlanRequest::FitIn { .. })), "{last:?}");
}

#[test]
fn a_straight_beside_track_takes_the_distance_of_its_system() {
    let plan = vec![straight(0.0, 0.0), straight(0.0, 200.0)];
    let mut harness = holding(editor_with(plan));
    let article = straight_article();
    harness.state_mut().canvas.take(article, distances());
    harness.run();
    let near = harness.state().at(3.0, 63.0);
    harness.hover_at(near);
    harness.run();
    harness.get_by_label_contains("beside Straight 2: turned 0.0°, distance 60\u{a0}mm");
    click(&mut harness, near, Modifiers::NONE);
    let track = harness.state().editor.project().track();
    let laid = track.pieces().last().unwrap().curves()[0].bounds();
    assert!(laid.centre().distance(DVec2::new(50.0, 60.0)) < 1e-6);
}
