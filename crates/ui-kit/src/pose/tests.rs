// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Shape;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::Marked;
use spwk_theme::api::ColourToken;

use super::Pose;
use crate::button::Button;
use crate::check_box::CheckBox;
use crate::drop_down::DropDown;
use crate::kit::Kit;
use crate::platform::Platform;
use crate::tabs::Tabs;
use crate::test_kit;
use crate::text_field::TextField;

/// Shows one example of each component that takes a pose.
fn shown(pose: Option<Pose>) -> Harness<'static> {
    let kit = test_kit::kit(Platform::Windows);
    let kit = pose.map_or_else(|| kit.clone(), |pose| kit.posed(pose));
    let mut harness = test_kit::harness_with(kit, (), |ui, kit, ()| {
        Button::new("save", "Save").show(ui, kit);
        CheckBox::new("grid", "Show grid").show(ui, kit, Marked::No);
        DropDown::new("side", "Side", &["Left", "Right"]).show(ui, kit, 0);
        TextField::new("name", "Name").show(ui, kit, "Siding");
        Tabs::new("tabs", "Views", &["Track", "Notes"]).show(ui, kit, 0, |_, _| {});
    });
    harness.run();
    harness
}

/// How many rectangles are filled with `token` or outlined in it.
fn drawn_in(harness: &Harness<'_>, token: ColourToken) -> usize {
    let colour = test_kit::kit(Platform::Windows).colour(token);
    let shapes = harness.output().shapes.iter();
    let is_drawn = |shape: &Shape| matches!(shape, Shape::Rect(rect) if rect.rect != harness.ctx.content_rect() && (rect.fill == colour || rect.stroke.color == colour));
    shapes.filter(|shape| is_drawn(&shape.shape)).count()
}

#[test]
fn a_posed_component_looks_as_if_the_pointer_is_over_it() {
    assert_eq!(drawn_in(&shown(None), ColourToken::ButtonFillHover), 0);
    let hovered = shown(Some(Pose::Hovered));
    assert_eq!(drawn_in(&hovered, ColourToken::ButtonFillHover), 4);
    let idle = shown(Some(Pose::Rest));
    let field = hovered.get_by_label("Name").rect();
    assert_eq!(idle.get_by_label("Name").rect(), field);
    let border = |shape: &Shape| {
        let Shape::Rect(rect) = shape else {
            return None;
        };
        (rect.rect == field && !rect.stroke.is_empty()).then_some(rect.stroke)
    };
    let changed = hovered
        .output()
        .shapes
        .iter()
        .filter_map(|item| border(&item.shape))
        .any(|edge| {
            !idle
                .output()
                .shapes
                .iter()
                .any(|item| border(&item.shape) == Some(edge))
        });
    assert!(changed, "no hover outline at {field:?}");
}

#[test]
fn a_posed_button_looks_pressed() {
    assert_eq!(
        drawn_in(&shown(Some(Pose::Rest)), ColourToken::ButtonFillPressed),
        0
    );
    let pressed = shown(Some(Pose::Pressed));
    assert_eq!(drawn_in(&pressed, ColourToken::ButtonFillPressed), 3);
}

#[test]
fn every_posed_component_shows_the_focus_that_nothing_has() {
    let colour = test_kit::kit(Platform::Windows).colour(ColourToken::FocusInner);
    let outlines = |sample: &Harness<'_>| {
        sample
            .output()
            .shapes
            .iter()
            .filter(|item| {
                matches!(&item.shape, Shape::Rect(rect)
                if !rect.stroke.is_empty() && rect.stroke.color == colour)
            })
            .count()
    };
    assert_eq!(outlines(&shown(None)), 0);
    let focused = shown(Some(Pose::Focused));
    assert_eq!(outlines(&focused), 5);
    assert_eq!(test_kit::focused(&focused), None);
}

#[test]
fn an_unavailable_component_takes_no_pose_of_the_pointer() {
    let kit = test_kit::kit(Platform::Windows);
    for pose in [Pose::Hovered, Pose::Pressed] {
        let show = |ui: &mut eframe::egui::Ui, kit: &Kit, (): &mut ()| {
            ui.disable();
            Button::new("save", "Save").show(ui, kit);
        };
        let mut harness = test_kit::harness_with(kit.posed(pose), (), show);
        harness.run();
        assert_eq!(drawn_in(&harness, ColourToken::ButtonBorderDisabled), 1);
        assert_eq!(drawn_in(&harness, ColourToken::ButtonFillPressed), 0);
    }
}
