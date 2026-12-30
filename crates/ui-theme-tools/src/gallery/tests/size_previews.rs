// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The five illustrations of the size picker in the controls gallery.

use eframe::egui::accesskit::{Action, Role};
use eframe::egui::{Key, Rect, Shape};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, HarnessBuilder};
use spwk_ports_platform::api::InputCapabilities;
use spwk_theme::api as theme;

use super::{Bench, TALL};
use crate::gallery::Page;

const STATES: [&str; 5] = [
    "At rest",
    "Under pointer",
    "Pressed",
    "Focused",
    "Unavailable",
];

#[test]
fn the_control_size_example_names_every_choice_and_the_effective_size() {
    for (language, choices) in [
        (
            "en-GB",
            ["Automatic · Comfortable", "Compact", "Comfortable", "Touch"],
        ),
        (
            "de-DE",
            [
                "Automatisch · Komfortabel",
                "Kompakt",
                "Komfortabel",
                "Touch",
            ],
        ),
    ] {
        let harness = super::open(Page::Controls, TALL, language);
        for choice in choices {
            let options = harness.query_all_by_role_and_label(Role::RadioButton, choice);
            assert_eq!(options.count(), STATES.len(), "{language} {choice}");
        }
        assert_eq!(harness.state().answers, []);
    }
}

#[test]
fn size_previews_leave_focus_and_selection_alone() {
    let mut harness = super::open(Page::Controls, TALL, "en-GB");
    harness.get_by_role_and_label(Role::Button, "Close").focus();
    harness.run();
    harness.key_press_modifiers(eframe::egui::Modifiers::SHIFT, Key::Tab);
    harness.run();
    let before = harness
        .ctx
        .memory(eframe::egui::Memory::focused)
        .expect("real control before Close");
    assert!(
        !harness
            .get_by_role_and_label(Role::Slider, "Focused")
            .is_focused()
    );
    harness.run();
    for target in harness.query_all_by_role_and_label(Role::RadioButton, "Comfortable") {
        target.hover();
        target.click_accesskit();
    }
    harness.run();
    assert_eq!(
        harness.ctx.memory(eframe::egui::Memory::focused),
        Some(before)
    );
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Close")
            .is_focused()
    );
    for target in harness.query_all_by_role_and_label(Role::RadioButton, "Comfortable") {
        target.click();
    }
    harness.run();
    for state in STATES {
        let group = harness
            .query_all_by_role_and_label(Role::RadioGroup, state)
            .find(|group| group.query_by_label("Compact").is_some())
            .expect("size example with this state");
        for name in ["Automatic · Comfortable", "Compact", "Comfortable", "Touch"] {
            let option = group.get_by_role_and_label(Role::RadioButton, name);
            let node = option.accesskit_node();
            assert!(node.is_disabled(), "{state} {name} is inert");
            assert!(!node.is_focused(), "{state} {name} has no real focus");
            for action in [Action::Focus, Action::Click] {
                assert!(
                    !node.data().supports_action(action),
                    "{state} {name} {action:?}"
                );
            }
            assert_eq!(
                node.is_selected(),
                Some(name == "Compact"),
                "{state} {name}"
            );
        }
    }
    assert_eq!(harness.state().answers, []);
}

#[derive(Default, Debug)]
struct Marks {
    inside: f32,
    outside: usize,
    dashes: usize,
}

fn marks(harness: &Harness<'_, Bench>, target: Rect) -> Marks {
    let mut marks = Marks::default();
    for clipped in &harness.output().shapes {
        if let Shape::Rect(frame) = &clipped.shape
            && !frame.stroke.is_empty()
            && target.contains(frame.rect.center())
            && frame.rect.contains(target.center())
        {
            if frame.rect.left() > target.left() && frame.rect.right() < target.right() {
                marks.inside = marks.inside.max(frame.stroke.width);
            } else if frame.rect.contains_rect(target) && frame.rect != target {
                marks.outside += 1;
            }
        } else if let Shape::LineSegment { points, .. } = &clipped.shape
            && points.iter().all(|p| target.contains(*p))
        {
            marks.dashes += 1;
        }
    }
    marks
}

#[test]
fn the_five_size_previews_show_distinct_feedback_in_every_theme() {
    let dark = theme::default_theme().expect("Dark");
    let others = theme::bundled_themes(&dark).expect("bundled themes");
    for theme in std::iter::once(dark).chain(others) {
        let builder = HarnessBuilder::default().with_size(TALL);
        let harness = super::open_with(builder, Page::Controls, &theme, "en-GB");
        let [rest, hover, press, focus, unavailable] = STATES.map(|state| {
            let target = harness
                .query_all_by_role_and_label(Role::RadioGroup, state)
                .find_map(|group| group.query_by_role_and_label(Role::RadioButton, "Comfortable"))
                .expect("feedback on Comfortable");
            marks(&harness, target.rect())
        });
        let name = theme.id();
        assert!(hover.inside > rest.inside, "{name} {hover:?} {rest:?}");
        assert!(press.inside > hover.inside, "{name} {press:?} {hover:?}");
        assert!(focus.outside > press.outside, "{name} {focus:?} {press:?}");
        assert!(
            unavailable.dashes > rest.dashes,
            "{name} {unavailable:?} {rest:?}"
        );
    }
}

#[test]
fn only_touch_input_overrides_the_compact_sample_choice() {
    let theme = theme::default_theme().expect("Dark");
    for input in [
        InputCapabilities::Precise,
        InputCapabilities::Unknown,
        InputCapabilities::Hybrid,
        InputCapabilities::Touch,
    ] {
        let builder = HarnessBuilder::default().with_size(TALL);
        let harness = super::open_with_input(builder, Page::Controls, &theme, "en-GB", input);
        let label = if matches!(
            input,
            InputCapabilities::Precise | InputCapabilities::Unknown
        ) {
            "Automatic · Comfortable"
        } else {
            "Automatic · Touch"
        };
        let buttons = harness.query_all_by_role_and_label(Role::RadioButton, label);
        assert_eq!(buttons.count(), STATES.len(), "{input:?} {label}");
        let notice = "This example uses Touch because only touch input is available.";
        let notices = harness
            .query_all_by_role_and_label(Role::Status, notice)
            .count();
        assert_eq!(
            notices,
            if input == InputCapabilities::Touch {
                STATES.len()
            } else {
                0
            },
            "{input:?}"
        );
    }
}
