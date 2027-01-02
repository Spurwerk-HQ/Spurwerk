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
        if kit.theme().brand_mode().is_none() {
            style.visuals.selection = selection(kit);
        }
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
    if let Some((palette, controls)) = theme.portable_colours() {
        return Some(ViewTheme::new(palette, kit.density, motion(kit)).with_controls(controls));
    }
    let colour = |token| theme.colour(token).opaque_rgb();
    let mut palette = Palette::brand(theme.display_mode());
    palette.canvas = colour(Role::SurfaceWindow)?;
    palette.panel = colour(Role::SurfacePanel)?;
    palette.selection = if theme.brand_mode().is_some() {
        colour(Role::SelectionFill)?
    } else {
        palette.panel
    };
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
    spacing.tooltip_width = spwk_theme::api::MAX_TOAST_WIDTH.get();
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
        hovered: {
            let mut visuals = control(ColourToken::SurfaceHover, border, text);
            if kit.theme().uses_system_colours() {
                visuals.bg_stroke = kit.stroke(LengthToken::StrokeHover, ColourToken::BorderHover);
            }
            visuals
        },
        active: control(ColourToken::SurfacePressed, border, text),
        open: control(ColourToken::SurfacePressed, border, text),
    }
}

#[cfg(test)]
mod tests;
