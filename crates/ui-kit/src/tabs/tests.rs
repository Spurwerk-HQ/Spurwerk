// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;

use crate::platform::Platform;
use crate::test_kit::harness;

const NAMES: [&str; 3] = ["Track", "Wiring", "Notes"];

fn tabs(names: &'static [&'static str]) -> Harness<'static, usize> {
    harness(Platform::Windows, 0, move |ui, kit, selected| {
        let tabs = Tabs::new("views", "Views", names).workspace(&[], "");
        let changed = tabs.show(ui, kit, *selected, |ui, index| {
            crate::button::Button::new("action", "Action").show(ui, kit);
            ui.label(format!("Panel {index}"));
        });
        if let Some(index) = changed {
            *selected = index;
        }
    })
}

fn tab<'tree>(harness: &'tree Harness<'_, usize>, name: &'tree str) -> Node<'tree> {
    harness.get_by_role_and_label(Role::Tab, name)
}

#[test]
fn the_workspace_marker_uses_the_brand_navigation_colour() {
    let harness = tabs(&NAMES);
    let bounds = tab(&harness, "Track").rect();
    let palette = flieder_egui::design::Palette::brand(flieder_egui::design::Mode::Dark);
    let marker = flieder_egui::appearance::colour(palette.workspace().nav_marker);
    assert!(harness.output().shapes.iter().any(|clip| {
        matches!(&clip.shape, eframe::egui::Shape::LineSegment {points,stroke}
            if stroke.color == marker && (stroke.width - f32::from(metrics::WORKSPACE_TAB)).abs() < f32::EPSILON && points.iter().all(|point| bounds.contains(*point)))
    }));
}

#[test]
fn tell_their_roles_names_and_the_selected_one() {
    let harness = tabs(&NAMES);
    let list = harness.get_by_role(Role::TabList);
    assert_eq!(list.accesskit_node().label().as_deref(), Some("Views"));
    let panel = harness.get_by_role(Role::TabPanel);
    assert!(panel.accesskit_node().bounding_box().is_some());
    assert_eq!(panel.accesskit_node().label().as_deref(), Some("Track"));
    let selected = NAMES.map(|name| tab(&harness, name).accesskit_node().is_selected());
    assert_eq!(selected, [Some(true), Some(false), Some(false)]);
}

#[test]
fn arrows_select_and_wrap_around() {
    let mut harness = tabs(&NAMES);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(tab(&harness, "Track").is_focused());
    let steps = [
        (Key::ArrowRight, 1),
        (Key::ArrowRight, 2),
        (Key::ArrowRight, 0),
        (Key::ArrowLeft, 2),
        (Key::Home, 0),
        (Key::End, 2),
    ];
    for (key, index) in steps {
        harness.key_press(key);
        harness.run();
        assert_eq!(*harness.state(), index, "{key:?}");
        assert!(tab(&harness, NAMES[index]).is_focused(), "{key:?}");
    }
    assert!(harness.query_all_by_value("Panel 2").next().is_some());
}

#[test]
fn tab_moves_into_the_panel() {
    let mut harness = tabs(&NAMES);
    for _ in 0..2 {
        harness.key_press(Key::Tab);
        harness.run();
    }
    assert!(harness.get_by_label("Action").is_focused());
}

#[test]
fn a_click_selects_and_keeps_the_focus() {
    let mut harness = tabs(&NAMES);
    tab(&harness, "Notes").click();
    harness.run();
    assert_eq!(*harness.state(), 2);
    assert!(tab(&harness, "Notes").is_focused());
}

#[test]
fn long_names_are_cut_so_that_all_tabs_fit() {
    const LONG: [&str; 3] = [
        "A name that is much too long for a tab of this width",
        "Another name that is much too long for a tab of this width",
        "Notes",
    ];
    let harness = tabs(&LONG);
    let window = harness.ctx.content_rect();
    for name in LONG {
        assert!(window.contains_rect(tab(&harness, name).rect()), "{name}");
    }
}

#[test]
fn large_labels_scroll_with_keyboard_focus_instead_of_disappearing() {
    let kit = crate::test_kit::kit(Platform::Windows).with_text_scale(3.0);
    let mut harness = crate::test_kit::harness_with(kit, 0, |ui, kit, selected| {
        let tabs = Tabs::new("views", "Views", &NAMES);
        if let Some(index) = tabs.show(ui, kit, *selected, |_, _| {}) {
            *selected = index;
        }
    });
    harness.set_size(eframe::egui::vec2(260.0, 200.0));
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    for (name, key) in [
        ("Track", Key::Home),
        ("Notes", Key::End),
        ("Wiring", Key::ArrowLeft),
    ] {
        harness.key_press(key);
        harness.run();
        let node = tab(&harness, name);
        assert!(node.is_focused());
        let bounds = harness.ctx.content_rect();
        assert!(
            bounds.contains_rect(node.rect()),
            "{name} {:?} {bounds:?}",
            node.rect()
        );
        assert!(
            harness.output().shapes.iter().any(|clip| {
                let eframe::egui::Shape::Text(text) = &clip.shape else {
                    return false;
                };
                text.galley.text() == name && !text.galley.elided
            }),
            "{name}"
        );
    }
}
