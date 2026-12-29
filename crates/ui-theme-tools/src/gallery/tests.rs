// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

#[cfg(windows)]
mod looks;
mod size_previews;

use std::collections::BTreeSet;

use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Shape;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::HarnessBuilder;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_l10n::api::Languages;
use spwk_ports_platform::api::{ControlSize, InputCapabilities};
use spwk_theme::api::InstalledTheme;
use spwk_ui_kit::api::Platform;

use super::*;

/// Large enough for the longest page.
const TALL: Vec2 = Vec2::new(1100.0, 5500.0);
/// The smallest window of the program (design system 05).
const SMALLEST: Vec2 = Vec2::new(320.0, 400.0);

struct Bench {
    gallery: Gallery,
    answers: Vec<GalleryAnswer>,
}

fn translator(tag: &str) -> Translator {
    Translator::new(&Languages::bundled().unwrap(), tag).unwrap()
}

fn open_with(
    builder: HarnessBuilder<Bench>,
    page: Page,
    theme: &InstalledTheme,
    language: &str,
) -> Harness<'static, Bench> {
    open_with_input(builder, page, theme, language, InputCapabilities::Unknown)
}

fn open_with_input(
    builder: HarnessBuilder<Bench>,
    page: Page,
    theme: &InstalledTheme,
    language: &str,
    input: InputCapabilities,
) -> Harness<'static, Bench> {
    let translator = translator(language);
    let name = theme.name(language).to_owned();
    let kit = Kit::new(theme.theme().clone(), Platform::Windows)
        .with_control_size(ControlSize::Automatic, input);
    let installed = kit.clone();
    let builder = builder
        .with_max_steps(16)
        .with_context_setup(move |context| installed.install(context, &[]));
    let bench = Bench {
        gallery: Gallery {
            page,
            ..Gallery::default()
        },
        answers: Vec::new(),
    };
    let mut harness = builder.build_ui_state(
        move |ui, bench| {
            let view = GalleryView {
                kit: &kit,
                translator: &translator,
                themes: Choices {
                    names: &[&name, "Light"],
                    selected: Some(0),
                },
                scales: Choices {
                    names: &["100 %", "200 %"],
                    selected: Some(0),
                },
                lengths: LengthUnit::Millimetres,
            };
            let answer = bench.gallery.show(ui, &view);
            if answer != GalleryAnswer::Open {
                bench.answers.push(answer);
            }
        },
        bench,
    );
    harness.run_steps(3);
    harness
}

fn open(page: Page, size: Vec2, language: &str) -> Harness<'static, Bench> {
    let theme = spwk_theme::api::default_theme().unwrap();
    open_with(Harness::builder().with_size(size), page, &theme, language)
}

fn labels(harness: &Harness<'_, Bench>) -> BTreeSet<String> {
    let tree = harness.root();
    let nodes = tree.children_recursive();
    nodes
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

#[test]
fn every_state_of_a_control_has_its_name() {
    for page in [Page::Controls, Page::Fields] {
        let harness = open(page, TALL, "en-GB");
        let labels = labels(&harness);
        for state in [
            "At rest",
            "Under pointer",
            "Pressed",
            "Focused",
            "Unavailable",
        ] {
            assert!(labels.contains(state), "{page:?} {state}");
        }
    }
}

#[test]
fn every_usable_element_has_a_role_and_a_name() {
    for page in Page::ALL {
        let harness = open(page, TALL, "en-GB");
        let tree = harness.root();
        for node in tree.children_recursive() {
            let node = node.accesskit_node();
            if !node.data().supports_action(Action::Focus) {
                continue;
            }
            assert_ne!(node.role(), Role::Unknown, "{page:?} {node:?}");
            let has_name = node.label().is_some_and(|label| !label.is_empty());
            assert!(has_name, "{page:?} {:?} {:?}", node.role(), node.value());
        }
    }
}

#[test]
fn every_token_is_there() {
    let harness = open(Page::Tokens, TALL, "en-GB");
    let read = |name: &str| harness.query_all_by_value(name).count() > 0;
    let colours = spwk_theme::api::ColourToken::ALL
        .iter()
        .map(|one| one.name());
    let lengths = spwk_theme::api::LengthToken::ALL
        .iter()
        .map(|one| one.name());
    let texts = spwk_theme::api::TextToken::ALL.iter().map(|one| one.name());
    let durations = spwk_theme::api::DurationToken::ALL
        .iter()
        .map(|one| one.name());
    let easings = spwk_theme::api::EasingToken::ALL
        .iter()
        .map(|one| one.name());
    let patterns = spwk_theme::api::PatternToken::ALL
        .iter()
        .map(|one| one.name());
    let names = colours.chain(lengths).chain(texts).chain(durations);
    for name in names.chain(easings).chain(patterns) {
        assert!(read(name) || labels(&harness).contains(name), "{name}");
    }
}

#[test]
fn the_dot_pattern_shows_round_dots() {
    let harness = open(Page::Tokens, TALL, "en-GB");
    let name = spwk_theme::api::PatternToken::Dot.name();
    let label = harness
        .query_by_value(name)
        .or_else(|| harness.query_by_label(name))
        .unwrap();
    let bounds = label.accesskit_node().bounding_box().unwrap();
    let dots = harness.output().shapes.iter().filter(|clipped| {
        let Shape::Circle(circle) = &clipped.shape else {
            return false;
        };
        let within_label = (bounds.x0..=bounds.x1).contains(&f64::from(circle.center.x));
        within_label && f64::from(circle.center.y) < bounds.y0 && circle.fill.a() > 0
    });
    assert!(dots.count() >= 2);
}

#[test]
fn a_safety_control_does_nothing_and_says_so() {
    let mut harness = open(Page::Safety, TALL, "en-GB");
    let said = |harness: &Harness<'_, Bench>, text: &str| {
        harness.query_all_by_value(text).count() + harness.query_all_by_label(text).count() > 0
    };
    assert!(said(
        &harness,
        "These controls do nothing. They stop no train and switch no power."
    ));
    let used = "Nothing happened, because these are examples.";
    assert!(!said(&harness, used));
    let stops = harness.query_all_by_label("Emergency stop");
    stops.into_iter().next().unwrap().click();
    harness.run_steps(3);
    assert!(said(&harness, used));
    assert_eq!(harness.state().answers, []);
}

#[test]
fn the_keyboard_reaches_the_theme_and_every_page() {
    let mut harness = open(Page::Controls, TALL, "en-GB");
    let is_on_tabs = |harness: &Harness<'_, Bench>| {
        let tab = harness.get_by_role_and_label(Role::Tab, "Controls");
        tab.accesskit_node().is_focused()
    };
    for _ in 0..8 {
        if is_on_tabs(&harness) {
            break;
        }
        harness.key_press(Key::Tab);
        harness.run_steps(2);
    }
    assert!(is_on_tabs(&harness));
    for page in Page::ALL.iter().skip(1) {
        harness.key_press(Key::ArrowDown);
        harness.run_steps(3);
        assert_eq!(harness.state().gallery.page, *page);
    }
    harness.key_press_modifiers(Modifiers::NONE, Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().answers, [GalleryAnswer::Closed]);
}

#[test]
fn shortcut_previews_keep_the_same_field_width() {
    let harness = open(Page::Fields, TALL, "en-GB");
    let width = |label| {
        harness
            .get_by_role_and_label(Role::Button, label)
            .rect()
            .width()
    };
    for label in ["At rest", "Under pointer", "Pressed", "Unavailable"] {
        assert!((width(label) - width("Focused")).abs() < 1.0, "{label}");
    }
}

#[test]
fn every_page_fits_the_smallest_window_in_every_language() {
    for language in ["en-GB", "de-DE"] {
        for page in Page::ALL {
            let harness = open(page, SMALLEST, language);
            let tree = harness.root();
            for node in tree.children_recursive() {
                let Some(place) = node.accesskit_node().bounding_box() else {
                    continue;
                };
                let role = node.accesskit_node().role();
                let scrolls = page == Page::Safety && role == Role::Button;
                let is_inside =
                    place.x0 >= -0.5 && (scrolls || place.x1 <= f64::from(SMALLEST.x) + 0.5);
                let label = node.accesskit_node().label();
                assert!(is_inside, "{language} {page:?} {label:?} {place:?}");
            }
        }
    }
}
