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
use eframe::egui::Vec2;
use eframe::egui::Visuals;
use eframe::egui::style::Interaction;
use eframe::egui::style::Selection;
use eframe::egui::style::Spacing;
use eframe::egui::style::TextCursorStyle;
use eframe::egui::style::WidgetVisuals;
use eframe::egui::style::Widgets;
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

fn style(kit: &Kit) -> Style {
    Style {
        text_styles: text_styles(kit),
        spacing: spacing(kit),
        interaction: Interaction {
            tooltip_delay: kit.seconds(DurationToken::DelayTooltip),
            ..Interaction::default()
        },
        visuals: visuals(kit),
        animation_time: kit.seconds(DurationToken::MotionFast),
        ..Style::default()
    }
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

fn spacing(kit: &Kit) -> Spacing {
    let related = kit.length(LengthToken::Space2);
    let control = kit.length(LengthToken::SizeControl);
    let line_height = kit.theme().text_style(TextToken::Body).line_height.get();
    Spacing {
        item_spacing: Vec2::new(related, related),
        window_margin: Margin::from(kit.length(LengthToken::Space6)),
        menu_margin: Margin::from(kit.length(LengthToken::Space1)),
        button_padding: Vec2::new(
            kit.length(LengthToken::Space3),
            (control - line_height) / 2.0,
        ),
        interact_size: Vec2::new(kit.length(LengthToken::SizeTargetMin), control),
        icon_width: kit.length(LengthToken::SizeIconSmall),
        icon_spacing: kit.length(LengthToken::Space1),
        indent: kit.length(LengthToken::Space4),
        ..Spacing::default()
    }
}

fn visuals(kit: &Kit) -> Visuals {
    let base = if kit.theme().is_light() {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    let square = kit.radius(LengthToken::RadiusNone);
    let cursor_width = base.text_cursor.stroke.width.max(kit.cursor_width());
    Visuals {
        weak_text_color: Some(kit.colour(ColourToken::TextSecondary)),
        widgets: widgets(kit),
        selection: Selection {
            bg_fill: kit.colour(ColourToken::SelectionFill),
            stroke: kit.stroke(LengthToken::StrokeControl, ColourToken::SelectionOnFill),
        },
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
        panel_fill: kit.colour(ColourToken::SurfacePanel),
        popup_shadow: Shadow::NONE,
        disabled_alpha: 1.0,
        text_cursor: TextCursorStyle {
            stroke: Stroke::new(cursor_width, kit.colour(ColourToken::TextPrimary)),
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
            kit.colour(ColourToken::SurfacePanel)
        );
        assert_eq!(style.visuals.window_shadow, Shadow::NONE);
        assert_eq!(style.visuals.popup_shadow, Shadow::NONE);
        assert_eq!(style.spacing.interact_size.y, 28.0);
        let button = style.spacing.button_padding.y * 2.0 + 20.0;
        assert_eq!(button, 28.0, "a button is as high as a control");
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
