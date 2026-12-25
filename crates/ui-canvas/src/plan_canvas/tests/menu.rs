// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Asking for the context menu of the plan.

use super::*;

fn secondary_click(harness: &mut Harness<'_, Desk>, pos: Pos2) {
    harness.hover_at(pos);
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    }
}

fn menus(harness: &Harness<'_, Desk>) -> usize {
    let requests = harness.state().requests.iter();
    requests
        .filter(|request| matches!(request, PlanRequest::Menu(_)))
        .count()
}

#[test]
fn a_secondary_click_selects_what_lies_under_the_pointer() {
    let mut harness = shown(three());
    let [first, second] = [0, 1].map(|place| harness.state().middle(place));
    click(&mut harness, first, Modifiers::NONE);
    secondary_click(&mut harness, second);
    assert_eq!(selected(&harness), [1]);
    assert_eq!(menus(&harness), 1);

    secondary_click(&mut harness, first + Vec2::new(0.0, -100.0));
    assert_eq!(selected(&harness), Vec::<usize>::new());
    assert_eq!(menus(&harness), 2);
}

#[test]
fn a_secondary_click_on_the_selection_keeps_all_of_it() {
    let mut harness = shown(three());
    let [first, second] = [0, 1].map(|place| harness.state().middle(place));
    click(&mut harness, first, Modifiers::NONE);
    click(&mut harness, second, Modifiers::COMMAND);
    secondary_click(&mut harness, first);
    assert_eq!(selected(&harness), [0, 1]);
    assert_eq!(menus(&harness), 1);
}

#[test]
fn the_menu_key_takes_the_object_in_focus_when_nothing_is_selected() {
    let mut harness = shown(three());
    harness.key_press(Key::Tab);
    harness.run();
    let focused = harness.state().selection.focused().unwrap();
    harness.key_press(Key::Menu);
    harness.run();
    let selection = &harness.state().selection;
    assert_eq!(selection.objects(), &[focused].into());
    assert_eq!(menus(&harness), 1);
}

#[test]
fn a_menu_leaves_the_selection_alone_while_the_user_measures() {
    let mut harness = shown(three());
    let [first, second] = [0, 1].map(|place| harness.state().middle(place));
    click(&mut harness, first, Modifiers::NONE);
    let ruler = Tool::Measure(crate::measurement::Instrument::Ruler);
    harness.state_mut().canvas.set_tool(ruler);
    harness.run();
    secondary_click(&mut harness, second);
    assert_eq!(selected(&harness), [0]);
    assert_eq!(menus(&harness), 1);
}
