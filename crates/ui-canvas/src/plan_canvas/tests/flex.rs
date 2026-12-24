// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Laying flex track.

use spwk_shared_kernel::api::Length;
use spwk_track::api::Source;
use spwk_track::api::TrackDistances;

use super::*;
use crate::test_plan::flex_article;

/// The canvas with the focus, flex track in hand, and a straight whose end lies 400 mm ahead and
/// 30 mm to the left of the free end where the track goes on.
fn holding(minimum: Option<f64>) -> Harness<'static, Desk> {
    let mut editor = editor_with(vec![straight(0.0, 0.0), straight(500.0, 30.0)]);
    let minimum = minimum.map(Length::from_millimetres);
    let settings = editor.project().settings().clone();
    let settings = settings.with_minimum_radius(minimum).unwrap();
    editor.execute(Command::ChangeSettings(settings)).unwrap();
    let mut harness = shown(editor);
    press(&mut harness, Key::Tab);
    let distances = TrackDistances::new(None, []);
    harness.state_mut().canvas.take(flex_article(), distances);
    harness.run();
    harness
}

fn press(harness: &mut Harness<'_, Desk>, key: Key) {
    harness.key_press(key);
    harness.run();
}

fn counts(harness: &Harness<'_, Desk>) -> (usize, usize) {
    let track = harness.state().editor.project().track();
    (track.pieces().count(), track.connections().count())
}

#[test]
fn flex_track_joins_the_next_free_end_without_a_kink() {
    let mut harness = holding(None);
    harness.get_by_label_contains("F300 at Straight 2");
    press(&mut harness, Key::Enter);
    assert_eq!(counts(&harness), (2, 0), "only its start is fixed");
    harness.get_by_label("Straight: 300\u{a0}mm, 0.0°");
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::Enter);
    assert_eq!(counts(&harness), (3, 2));
    let editor = &mut harness.state_mut().editor;
    let laid = editor.project().track().pieces().last().unwrap();
    assert_eq!(laid.source, Source::Flex(flex_article().id));
    let curve = laid.curves()[0];
    for end in [curve.start(), curve.end()] {
        assert!(end.direction.normalised().degrees().abs() < 1e-6);
    }
    editor.undo().unwrap();
    assert_eq!(counts(&harness), (2, 0));
}

#[test]
fn a_click_ends_flex_track_and_the_next_piece_goes_on_there() {
    let mut harness = holding(None);
    press(&mut harness, Key::Enter);
    let at = harness.state().at(200.0, 40.0);
    click(&mut harness, at, Modifiers::NONE);
    assert_eq!(counts(&harness), (3, 1));
    let at = harness.state().at(500.0, 30.0);
    click(&mut harness, at, Modifiers::NONE);
    assert_eq!(counts(&harness), (4, 3));
}

#[test]
fn flex_track_that_would_be_too_tight_is_not_laid_and_says_so() {
    let mut harness = holding(Some(5000.0));
    press(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowRight);
    harness.get_by_label("Too tight: the minimum radius is 5,000\u{a0}mm");
    press(&mut harness, Key::Enter);
    assert_eq!(counts(&harness), (2, 0));
}

#[test]
fn escape_frees_the_start_before_it_drops_the_track() {
    let mut harness = holding(None);
    press(&mut harness, Key::Enter);
    press(&mut harness, Key::Escape);
    harness.get_by_label_contains("F300 at Straight 2");
    press(&mut harness, Key::Escape);
    assert!(harness.state().canvas.in_hand().is_none());
}

#[test]
fn the_end_moves_in_small_steps() {
    let mut harness = holding(None);
    press(&mut harness, Key::Enter);
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowRight);
    harness.run();
    harness.get_by_label("Straight: 301\u{a0}mm, 0.0°");
}
