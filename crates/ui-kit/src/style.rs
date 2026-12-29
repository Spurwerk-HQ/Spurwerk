// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A theme as egui's style, so that egui's own widgets follow the design system.

use std::collections::BTreeMap;

use eframe::egui;
use eframe::egui::Context;
use eframe::egui::FontId;
use eframe::egui::Margin;
use eframe::egui::Shadow;
use eframe::egui::Stroke;
use eframe::egui::Style;
use eframe::egui::Visuals;
use eframe::egui::style::Interaction;
use eframe::egui::style::Selection;
use eframe::egui::style::Spacing;
use eframe::egui::style::TextCursorStyle;
use eframe::egui::style::WidgetVisuals;
use eframe::egui::style::Widgets;
use flieder_egui::Motion;
use flieder_egui::ViewTheme;
use flieder_egui::appearance;
use flieder_egui::design::ControlColours;
use flieder_egui::design::ControlSurfaces;
use flieder_egui::design::Focus;
use flieder_egui::design::Palette;

use flieder_egui::design::Selection as ItemSelection;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::kit::Kit;

/// Draws everything in `context` with the values of the kit's theme from the next frame on.
pub(crate) fn apply_theme(context: &Context, kit: &Kit) {
    let style = style(kit);
    let base = if kit.theme().is_light() {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    };
    context.set_theme(base);
    context.all_styles_mut(|current| current.clone_from(&style));
}

fn motion(kit: &Kit) -> Motion {
    if kit.seconds(DurationToken::MotionFast) == 0.0 {
        Motion::Reduced
    } else {
        Motion::Standard
    }
}

fn style(kit: &Kit) -> Style {
    let seconds = kit.seconds(DurationToken::MotionFast);
    let motion = motion(kit);
    let mut style = Style {
        text_styles: text_styles(kit),
        interaction: Interaction {
            tooltip_delay: kit.seconds(DurationToken::DelayTooltip),
            ..Interaction::default()
        },
        ..Style::default()
    };
    if let Some(view) = view(kit) {
        view.apply(&mut style);
        // Native text selection uses a different role from links.
        style.visuals.selection = selection(kit);
    } else {
        appearance::layout(&mut style, kit.density, motion);
        style.visuals = visuals(kit);
    }
    style.animation_time = seconds;
    let cursor = &mut style.visuals.text_cursor.stroke;
    cursor.width = cursor.width.max(kit.cursor_width());
    style.visuals.image_loading_spinners = motion == Motion::Standard;
    spacing(kit, &mut style.spacing);
    style
}

/// Translucent roles need their actual backdrop and system colours have their own mapping.
pub(crate) fn view(kit: &Kit) -> Option<ViewTheme> {
    use spwk_theme::api::ColourToken as Role;

    let theme = kit.theme();
    if theme.uses_system_colours() {
        return None;
    }
    let colour = |token| theme.colour(token).opaque_rgb();
    let mut palette = Palette::brand(theme.display_mode());
    palette.canvas = colour(Role::SurfaceWindow)?;
    palette.panel = colour(Role::SurfacePanel)?;
    palette.selection = palette.panel;
    palette.control = colour(Role::SurfaceSunken)?;
    palette.border = colour(Role::BorderControl)?;
    palette.text = colour(Role::TextPrimary)?;
    palette.secondary = colour(Role::TextSecondary)?;
    palette.accent = colour(Role::TextLink)?;
    palette.accent_fill = colour(Role::AccentFill)?;
    palette.on_accent = colour(Role::AccentOnFill)?;
    palette.error = colour(Role::StatusErrorText)?;
    palette.warning = colour(Role::StatusWarningText)?;
    palette.success = colour(Role::StatusSuccessText)?;

    let focus = Focus::new(colour(Role::FocusRing)?, colour(Role::FocusInner)?);
    let selected = ItemSelection::new(
        colour(Role::SelectionFill)?,
        colour(Role::SelectionOnFill)?,
        colour(Role::SelectionIndicator)?,
    );
    let surfaces = ControlSurfaces::new(
        colour(Role::SurfaceRaised)?,
        colour(Role::SurfaceHover)?,
        colour(Role::SurfacePressed)?,
    );
    let controls = ControlColours::new(palette.accent, colour(Role::AccentEdge)?, focus, selected)
        .with_surfaces(surfaces);
    Some(ViewTheme::new(palette, kit.density, motion(kit)).with_controls(controls))
}

fn text_styles(kit: &Kit) -> BTreeMap<egui::TextStyle, FontId> {
    let styles = [
        (egui::TextStyle::Small, TextToken::Caption),
        (egui::TextStyle::Body, TextToken::Body),
        (egui::TextStyle::Button, TextToken::Body),
        (egui::TextStyle::Monospace, TextToken::Number),
        (egui::TextStyle::Heading, TextToken::Subtitle),
    ];
    styles
        .into_iter()
        .map(|(style, token)| (style, kit.font(token)))
        .collect()
}

fn spacing(kit: &Kit, spacing: &mut Spacing) {
    spacing.window_margin = Margin::from(kit.length(LengthToken::Space6));
    spacing.menu_margin = Margin::from(kit.length(LengthToken::Space1));
    spacing.icon_width = kit.length(LengthToken::SizeIconSmall);
    spacing.icon_spacing = kit.length(LengthToken::Space1);
    spacing.indent = kit.length(LengthToken::Space4);
}

fn selection(kit: &Kit) -> Selection {
    Selection {
        bg_fill: kit.colour(ColourToken::SelectionFill),
        stroke: kit.stroke(LengthToken::StrokeControl, ColourToken::SelectionOnFill),
    }
}

fn visuals(kit: &Kit) -> Visuals {
    let base = if kit.theme().is_light() {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    let square = kit.radius(LengthToken::RadiusNone);
    Visuals {
        weak_text_color: Some(kit.colour(ColourToken::TextSecondary)),
        widgets: widgets(kit),
        selection: selection(kit),
        hyperlink_color: kit.colour(ColourToken::TextLink),
        faint_bg_color: kit.colour(ColourToken::SurfaceRaised),
        extreme_bg_color: kit.colour(ColourToken::SurfaceSunken),
        warn_fg_color: kit.colour(ColourToken::StatusWarningText),
        error_fg_color: kit.colour(ColourToken::StatusErrorText),
        window_corner_radius: square,
        window_shadow: Shadow::NONE,
        window_fill: kit.colour(ColourToken::SurfaceRaised),
        window_stroke: kit.stroke(LengthToken::StrokeControl, ColourToken::BorderControl),
        menu_corner_radius: square,
        panel_fill: kit.colour(ColourToken::SurfaceWindow),
        popup_shadow: Shadow::NONE,
        disabled_alpha: 1.0,
        text_cursor: TextCursorStyle {
            stroke: Stroke::new(
                base.text_cursor.stroke.width,
                kit.colour(ColourToken::TextPrimary),
            ),
            ..base.text_cursor
        },
        ..base
    }
}

fn widgets(kit: &Kit) -> Widgets {
    let control = |fill, border, content| {
        let fill = kit.colour(fill);
        WidgetVisuals {
            bg_fill: fill,
            weak_bg_fill: fill,
            bg_stroke: kit.stroke(LengthToken::StrokeControl, border),
            corner_radius: kit.radius(LengthToken::RadiusControl),
            fg_stroke: kit.stroke(LengthToken::StrokeIcon, content),
            expansion: 0.0,
        }
    };
    let text = ColourToken::TextPrimary;
    let border = ColourToken::BorderControl;
    Widgets {
        noninteractive: WidgetVisuals {
            bg_stroke: kit.stroke(LengthToken::StrokeHairline, ColourToken::BorderHairline),
            ..control(ColourToken::SurfacePanel, border, text)
        },
        inactive: control(ColourToken::SurfaceRaised, border, text),
        hovered: control(ColourToken::SurfaceHover, border, text),
        active: control(ColourToken::SurfacePressed, border, text),
        open: control(ColourToken::SurfacePressed, border, text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::Platform;
    use eframe::egui::Vec2;

    fn kit() -> Kit {
        Kit::new(spwk_theme::api::dark().unwrap(), Platform::Windows)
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
        assert_eq!(style.spacing.interact_size.y, 48.0);
        let button = kit.length(LengthToken::SizeControl);
        assert_eq!(button, 48.0, "a button is as high as a control");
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
            assert_eq!(style.spacing.interact_size.y, 48.0);
            assert_eq!(kit.length(LengthToken::SizeControl), 68.0);
            assert_eq!(style.spacing.item_spacing, Vec2::splat(12.0));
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
    fn compact_requires_precise_input() {
        use crate::button::Button;
        use crate::test_kit;
        use flieder_egui::design::{Capabilities, ControlRole, DensityPreference};

        for (requested, target, action, gap, label) in [
            (DensityPreference::Automatic, 36.0, 36.0, 8.0, 14.0),
            (DensityPreference::Comfortable, 36.0, 36.0, 8.0, 14.0),
            (DensityPreference::Compact, 28.0, 32.0, 6.0, 13.0),
            (DensityPreference::Touch, 48.0, 48.0, 12.0, 16.0),
        ] {
            for input in [
                Capabilities::Hybrid,
                Capabilities::Touch,
                Capabilities::Unknown,
            ] {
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
            assert_eq!(kit.length(LengthToken::RadiusControl), 6.0);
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
            let states = visuals.widgets;
            for (colour, token) in [
                (states.inactive.bg_fill, ColourToken::SurfaceRaised),
                (states.hovered.bg_fill, ColourToken::SurfaceHover),
                (states.active.bg_fill, ColourToken::SurfacePressed),
                (visuals.selection.bg_fill, ColourToken::SelectionFill),
                (visuals.selection.stroke.color, ColourToken::SelectionOnFill),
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
}
