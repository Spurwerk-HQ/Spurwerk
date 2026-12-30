// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use super::*;
use crate::platform::Platform;
use eframe::egui::Vec2;

fn kit() -> Kit {
    Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows)
}

#[test]
fn portable_controls_keep_link_and_item_colours_distinct() {
    let source = r##"schema = 2
id = "independent"
name = "Independent"
accent = "#008478"
[dark]
selection = "#242029"
item-fill = "#30243A"
link = "#FFFFFF"
"##;
    let default = spwk_theme::api::default_theme().unwrap();
    let bundled = spwk_theme::api::bundled_themes(&default).unwrap();
    let pack = spwk_theme::api::Pack::parse(source).unwrap();
    let (mut profiles, refused) = spwk_theme::api::install(&default, &bundled, vec![pack]);
    assert!(refused.is_empty(), "{refused:?}");
    let profile = profiles.pop().unwrap();
    let theme = profile.theme();
    let kit = Kit::new(theme.clone(), Platform::Windows);
    let view = view(&kit).unwrap();
    let controls = view.controls.unwrap();
    assert_ne!(view.palette.selection, controls.selection.fill);
    assert_ne!(view.palette.accent, controls.link);
    assert_eq!(
        view.palette.selection,
        flieder_egui::design::Rgb::new(0x24, 0x20, 0x29)
    );
    assert_eq!(
        Some(controls.selection.fill),
        theme.colour(ColourToken::SelectionFill).opaque_rgb()
    );
    assert_eq!(
        Some(controls.link),
        theme.colour(ColourToken::TextLink).opaque_rgb()
    );
}

#[test]
fn egui_takes_its_look_from_the_theme() {
    let context = Context::default();
    let kit = kit();
    apply_theme(&context, &kit);
    let style = context.global_style();
    assert_eq!(
        style.visuals.panel_fill,
        kit.colour(ColourToken::SurfaceWindow)
    );
    assert_eq!(style.visuals.window_shadow, Shadow::NONE);
    assert_eq!(style.visuals.popup_shadow, Shadow::NONE);
    assert_eq!(style.spacing.interact_size.y, 36.0);
    let button = kit.length(LengthToken::SizeControl);
    assert_eq!(button, 36.0, "a button is as high as a control");
}

#[test]
fn a_theme_with_a_light_ground_is_light_for_egui_too() {
    let dark = spwk_theme::api::default_theme().unwrap();
    for theme in spwk_theme::api::bundled_themes(&dark).unwrap() {
        let context = Context::default();
        apply_theme(
            &context,
            &Kit::new(theme.theme().clone(), Platform::Windows),
        );
        let is_dark = context.global_style().visuals.dark_mode;
        let expected = !["light", "high-contrast-light"].contains(&theme.id());
        assert_eq!(is_dark, expected, "{}", theme.id());
    }
}

#[test]
fn platform_adjustments_keep_delays_and_allow_extra_room_in_every_theme() {
    let dark = spwk_theme::api::default_theme().unwrap();
    let bundled = spwk_theme::api::bundled_themes(&dark).unwrap();
    for pack in std::iter::once(dark).chain(bundled) {
        let kit = Kit::new(pack.theme().without_motion(), Platform::Windows)
            .with_text_scale(2.0)
            .with_cursor_width(7.0);
        let style = style(&kit);
        assert_eq!(style.visuals.text_cursor.stroke.width, 7.0, "{}", pack.id());
        assert_eq!(style.spacing.interact_size.y, 36.0);
        assert_eq!(kit.length(LengthToken::SizeControl), 56.0);
        assert_eq!(style.spacing.item_spacing, Vec2::splat(8.0));
        assert_eq!(style.animation_time, 0.0);
        assert!(!style.visuals.image_loading_spinners);
        assert_eq!(style.interaction.tooltip_delay, 0.5);
        assert_eq!(style.text_styles[&egui::TextStyle::Body].size, 28.0);
    }
}

#[test]
fn the_window_uses_its_own_surface_in_every_mode() {
    let dark = spwk_theme::api::default_theme().unwrap();
    let bundled = spwk_theme::api::bundled_themes(&dark).unwrap();
    for theme in std::iter::once(dark).chain(bundled) {
        let kit = Kit::new(theme.theme().clone(), Platform::Windows);
        assert_eq!(
            style(&kit).visuals.panel_fill,
            kit.colour(ColourToken::SurfaceWindow),
            "{}",
            theme.id(),
        );
    }
}

#[test]
fn desktop_sizes_fall_back_without_direct_touch() {
    use crate::button::Button;
    use crate::test_kit;
    use flieder_egui::design::{Capabilities, ControlRole, DensityPreference};

    for (requested, target, action, gap, label) in [
        (DensityPreference::Automatic, 36.0, 36.0, 8.0, 14.0),
        (DensityPreference::Comfortable, 36.0, 36.0, 8.0, 14.0),
        (DensityPreference::Compact, 28.0, 32.0, 6.0, 13.0),
        (DensityPreference::Touch, 36.0, 36.0, 8.0, 14.0),
    ] {
        {
            let input = Capabilities::Touch;
            let kit = kit().with_density(requested, input);
            assert_eq!(kit.length(LengthToken::Space2), 12.0);
            assert_eq!(kit.length(LengthToken::SizeControl), 48.0);
            assert_eq!(kit.length(LengthToken::SizeRowDense), 48.0);
        }
        let kit = kit().with_density(requested, Capabilities::Precise);
        let style = style(&kit);
        assert_eq!(style.spacing.interact_size, Vec2::splat(target));
        assert_eq!(style.spacing.item_spacing, Vec2::splat(gap));
        assert_eq!(style.animation_time, 0.12);
        assert_eq!(
            kit.length(LengthToken::RadiusControl),
            f32::from(flieder_egui::design::metrics::CONTROL_RADIUS)
        );
        assert_eq!(kit.length(LengthToken::SizeRowDense), target);
        assert_eq!(kit.length(LengthToken::SizeControl), action);
        let mut harness = test_kit::harness_with(kit, (), move |ui, kit, ()| {
            let response = Button::new("save", "Save").show(ui, kit);
            assert_eq!(response.rect.height(), action);
            let search = flieder_egui::ControlLayout::new(ui, ControlRole::Search);
            assert_eq!(search.font.size, label);
            assert_eq!(search.size.target, action);
        });
        harness.run();
    }
}

#[test]
fn large_text_preserves_the_input_class_and_grows_the_measured_action() {
    use crate::button::Button;
    use crate::test_kit;
    use flieder_egui::design::{Capabilities, ControlRole, DensityPreference};

    let kit = kit()
        .with_density(DensityPreference::Compact, Capabilities::Precise)
        .with_text_scale(3.0);
    let mut harness = test_kit::harness_with(kit, (), |ui, kit, ()| {
        let action = flieder_egui::ControlLayout::new(ui, ControlRole::Action);
        assert_eq!(action.size.gap, 6.0);
        assert_eq!(action.font.size, 42.0);
        assert!(Button::new("save", "Save").show(ui, kit).rect.height() >= action.minimum.y);
    });
    harness.run();
}

#[test]
fn installed_profiles_drive_selection_and_interactive_surfaces() {
    let dark = spwk_theme::api::default_theme().unwrap();
    let bundled = spwk_theme::api::bundled_themes(&dark).unwrap();
    for pack in std::iter::once(dark).chain(bundled) {
        let kit = Kit::new(pack.theme().clone(), Platform::Windows);
        let view = view(&kit).expect("opaque profile");
        view.controls
            .expect("control roles")
            .validate(&view.palette)
            .unwrap_or_else(|error| panic!("{}: {error}", pack.id()));
        let visuals = style(&kit).visuals;
        let states = &visuals.widgets;
        let (text_fill, text_ink) = if kit.theme().brand_mode().is_some() {
            (ColourToken::TextLink, ColourToken::SurfaceSunken)
        } else {
            (ColourToken::SelectionFill, ColourToken::SelectionOnFill)
        };
        for (colour, token) in [
            (states.inactive.bg_fill, ColourToken::SurfaceRaised),
            (states.hovered.bg_fill, ColourToken::SurfaceHover),
            (states.active.bg_fill, ColourToken::SurfacePressed),
            (
                visuals.table_selected_row_fill(),
                ColourToken::SelectionFill,
            ),
            (
                appearance::colour(view.controls.expect("control roles").selection.ink),
                ColourToken::SelectionOnFill,
            ),
            (visuals.selection.bg_fill, text_fill),
            (visuals.selection.stroke.color, text_ink),
            (visuals.hyperlink_color, ColourToken::TextLink),
        ] {
            assert_eq!(colour, kit.colour(token), "{} {token:?}", pack.id());
        }
    }
}

#[test]
fn every_text_style_of_egui_has_a_font() {
    let styles = text_styles(&kit());
    for style in Style::default().text_styles.keys() {
        assert!(styles.contains_key(style), "{style}");
    }
}

#[test]
fn each_weight_has_a_family_of_its_own() {
    let kit = kit();
    let body = kit.font(TextToken::Body);
    let strong = kit.font(TextToken::BodyStrong);
    assert_eq!(body.size, strong.size);
    assert_ne!(body.family, strong.family);
}

#[test]
fn desktop_sizes_follow_the_confirmed_devices_for_every_bundled_profile() {
    use spwk_ports_platform::api::{ControlSize, InputCapabilities};

    let dark = spwk_theme::api::default_theme().unwrap();
    let bundled = spwk_theme::api::bundled_themes(&dark).unwrap();
    let compact = (32.0, 28.0, 6.0);
    let comfortable = (36.0, 36.0, 8.0);
    let touch = (48.0, 48.0, 12.0);
    let mut checks = 0;
    for pack in std::iter::once(dark).chain(bundled) {
        let initial = Kit::new(pack.theme().clone(), Platform::Windows);
        assert_eq!(initial.length(LengthToken::SizeControl), 36.0);
        for (input, dimensions) in [
            (
                InputCapabilities::Unknown,
                [comfortable, compact, comfortable, comfortable],
            ),
            (
                InputCapabilities::Precise,
                [comfortable, compact, comfortable, comfortable],
            ),
            (
                InputCapabilities::Hybrid,
                [touch, compact, comfortable, touch],
            ),
            (InputCapabilities::Touch, [touch; 4]),
        ] {
            let choices = [
                ControlSize::Automatic,
                ControlSize::Compact,
                ControlSize::Comfortable,
                ControlSize::Touch,
            ];
            for (choice, (expected, target, gap)) in choices.into_iter().zip(dimensions) {
                let current = initial.clone().with_control_size(choice, input);
                let actual = current.length(LengthToken::SizeControl);
                assert_eq!(actual, expected, "{} {input:?} {choice:?}", pack.id());
                assert_eq!(current.length(LengthToken::SizeRowDense), target);
                assert_eq!(current.length(LengthToken::Space2), gap);
                let spacing = style(&current).spacing;
                assert_eq!(spacing.interact_size, Vec2::splat(target));
                assert_eq!(spacing.item_spacing, Vec2::splat(gap));
                checks += 1;
            }
        }
    }
    assert_eq!(checks, 80);
}
