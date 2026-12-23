// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A theme as egui's style, so that egui's own widgets follow the design system.

use std::collections::BTreeMap;

use eframe::egui;
use eframe::egui::Color32;
use eframe::egui::Context;
use eframe::egui::CornerRadius;
use eframe::egui::FontFamily;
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
use eframe::egui::style::WidgetVisuals;
use eframe::egui::style::Widgets;
use spwk_theme::api::Colour;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::Mode;
use spwk_theme::api::TextStyle;
use spwk_theme::api::TextToken;
use spwk_theme::api::Theme;
use spwk_theme::api::Typeface;
use spwk_theme::api::Weight;

const SANS_SEMI_BOLD: &str = "sans-semi-bold";
const MONO_SEMI_BOLD: &str = "mono-semi-bold";

/// Draws everything in `context` with the values of `theme` from the next frame on.
pub fn apply_theme(context: &Context, theme: &Theme) {
    let style = style(theme);
    let base = match theme.mode() {
        Mode::Light => egui::Theme::Light,
        Mode::Dark | Mode::HighContrast => egui::Theme::Dark,
    };
    context.set_theme(base);
    context.all_styles_mut(|current| current.clone_from(&style));
}

/// The font of a text style.
#[must_use]
pub fn font_id(style: TextStyle) -> FontId {
    let family = match (style.face, style.weight) {
        (Typeface::Sans, Weight::Regular) => FontFamily::Proportional,
        (Typeface::Mono, Weight::Regular) => FontFamily::Monospace,
        (Typeface::Sans, Weight::SemiBold) => FontFamily::Name(SANS_SEMI_BOLD.into()),
        (Typeface::Mono, Weight::SemiBold) => FontFamily::Name(MONO_SEMI_BOLD.into()),
    };
    FontId::new(style.size.get(), family)
}

fn style(theme: &Theme) -> Style {
    Style {
        text_styles: text_styles(theme),
        spacing: spacing(theme),
        interaction: Interaction {
            tooltip_delay: seconds(theme, DurationToken::DelayTooltip),
            ..Interaction::default()
        },
        visuals: visuals(theme),
        animation_time: seconds(theme, DurationToken::MotionFast),
        ..Style::default()
    }
}

fn text_styles(theme: &Theme) -> BTreeMap<egui::TextStyle, FontId> {
    let styles = [
        (egui::TextStyle::Small, TextToken::Caption),
        (egui::TextStyle::Body, TextToken::Body),
        (egui::TextStyle::Button, TextToken::Body),
        (egui::TextStyle::Monospace, TextToken::Number),
        (egui::TextStyle::Heading, TextToken::Subtitle),
    ];
    styles
        .into_iter()
        .map(|(style, token)| (style, font_id(theme.text_style(token))))
        .collect()
}

fn spacing(theme: &Theme) -> Spacing {
    let length = |token| theme.length(token).get();
    let related = length(LengthToken::Space2);
    let control = length(LengthToken::SizeControl);
    let body = theme.text_style(TextToken::Body);
    Spacing {
        item_spacing: Vec2::new(related, related),
        window_margin: Margin::from(length(LengthToken::Space6)),
        menu_margin: Margin::from(length(LengthToken::Space1)),
        button_padding: Vec2::new(
            length(LengthToken::Space3),
            (control - body.line_height.get()) / 2.0,
        ),
        interact_size: Vec2::new(length(LengthToken::SizeTargetMin), control),
        icon_width: length(LengthToken::SizeIconSmall),
        icon_spacing: length(LengthToken::Space1),
        indent: length(LengthToken::Space4),
        ..Spacing::default()
    }
}

fn visuals(theme: &Theme) -> Visuals {
    let colour = |token| color32(theme.colour(token));
    let base = match theme.mode() {
        Mode::Light => Visuals::light(),
        Mode::Dark | Mode::HighContrast => Visuals::dark(),
    };
    let square = radius(theme, LengthToken::RadiusNone);
    Visuals {
        weak_text_color: Some(colour(ColourToken::TextSecondary)),
        widgets: widgets(theme),
        selection: Selection {
            bg_fill: colour(ColourToken::SelectionFill),
            stroke: stroke(
                theme,
                LengthToken::StrokeControl,
                ColourToken::SelectionOnFill,
            ),
        },
        hyperlink_color: colour(ColourToken::TextLink),
        faint_bg_color: colour(ColourToken::SurfaceRaised),
        extreme_bg_color: colour(ColourToken::SurfaceSunken),
        warn_fg_color: colour(ColourToken::StatusWarningText),
        error_fg_color: colour(ColourToken::StatusErrorText),
        window_corner_radius: square,
        window_shadow: Shadow::NONE,
        window_fill: colour(ColourToken::SurfaceRaised),
        window_stroke: stroke(
            theme,
            LengthToken::StrokeControl,
            ColourToken::BorderControl,
        ),
        menu_corner_radius: square,
        panel_fill: colour(ColourToken::SurfacePanel),
        popup_shadow: Shadow::NONE,
        ..base
    }
}

fn widgets(theme: &Theme) -> Widgets {
    let control = |fill, border, content| {
        let fill = color32(theme.colour(fill));
        WidgetVisuals {
            bg_fill: fill,
            weak_bg_fill: fill,
            bg_stroke: stroke(theme, LengthToken::StrokeControl, border),
            corner_radius: radius(theme, LengthToken::RadiusControl),
            fg_stroke: stroke(theme, LengthToken::StrokeIcon, content),
            expansion: 0.0,
        }
    };
    let text = ColourToken::TextPrimary;
    let border = ColourToken::BorderControl;
    Widgets {
        noninteractive: WidgetVisuals {
            bg_stroke: stroke(
                theme,
                LengthToken::StrokeHairline,
                ColourToken::BorderHairline,
            ),
            ..control(ColourToken::SurfacePanel, border, text)
        },
        inactive: control(ColourToken::SurfaceRaised, border, text),
        hovered: control(ColourToken::SurfaceHover, border, text),
        active: control(ColourToken::SurfacePressed, border, text),
        open: control(ColourToken::SurfacePressed, border, text),
    }
}

fn color32(colour: Colour) -> Color32 {
    Color32::from_rgba_unmultiplied(colour.red, colour.green, colour.blue, colour.alpha)
}

fn stroke(theme: &Theme, width: LengthToken, colour: ColourToken) -> Stroke {
    Stroke::new(theme.length(width).get(), color32(theme.colour(colour)))
}

fn radius(theme: &Theme, token: LengthToken) -> CornerRadius {
    CornerRadius::from(theme.length(token).get())
}

fn seconds(theme: &Theme, token: DurationToken) -> f32 {
    theme.duration(token).as_secs_f32()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egui_takes_its_look_from_the_theme() {
        let context = Context::default();
        let theme = spwk_theme::api::dark().unwrap();
        apply_theme(&context, &theme);
        let style = context.global_style();
        let panel = color32(theme.colour(ColourToken::SurfacePanel));
        assert_eq!(style.visuals.panel_fill, panel);
        assert_eq!(style.visuals.window_shadow, Shadow::NONE);
        assert_eq!(style.visuals.popup_shadow, Shadow::NONE);
        assert_eq!(style.spacing.interact_size.y, 28.0);
        let button = style.spacing.button_padding.y * 2.0 + 20.0;
        assert_eq!(button, 28.0, "a button is as high as a control");
    }

    #[test]
    fn every_text_style_of_egui_has_a_font() {
        let theme = spwk_theme::api::dark().unwrap();
        let styles = text_styles(&theme);
        for style in Style::default().text_styles.keys() {
            assert!(styles.contains_key(style), "{style}");
        }
    }

    #[test]
    fn each_weight_has_a_family_of_its_own() {
        let theme = spwk_theme::api::dark().unwrap();
        let body = font_id(theme.text_style(TextToken::Body));
        let strong = font_id(theme.text_style(TextToken::BodyStrong));
        assert_eq!(body.size, strong.size);
        assert_ne!(body.family, strong.family);
    }
}
