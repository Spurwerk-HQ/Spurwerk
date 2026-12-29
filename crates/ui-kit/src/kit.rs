// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every component draws with.

use eframe::egui::Color32;
use eframe::egui::Context;
use eframe::egui::CornerRadius;
use eframe::egui::FontId;
use eframe::egui::Painter;
use eframe::egui::Rect;
use eframe::egui::Stroke;
use flieder_egui::Density;
use flieder_egui::Motion;
use flieder_egui::design::Capabilities;
use flieder_egui::design::ControlRole;
use flieder_egui::design::DensityPreference;
use flieder_egui::system::Settings;
use spwk_ports_platform::api::{ControlSize, InputCapabilities};
use spwk_theme::api::Colour;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::Mode;
use spwk_theme::api::TextToken;
use spwk_theme::api::Theme;

use crate::focus;
use crate::font;
use crate::font::FallbackFont;
use crate::platform::Platform;
use crate::pose::Pose;
use crate::size_picker;
use crate::style;

/// The theme and the platform whose conventions the components follow.
#[derive(Clone, Debug)]
pub struct Kit {
    theme: Theme,
    pub(crate) density: Density,
    pub(crate) input: Capabilities,
    platform: Platform,
    /// The smallest width of the text cursor in points.
    cursor_width: f32,
    /// How much larger than in the theme the text is; at least 1.
    text_growth: f32,
    pose: Option<Pose>,
}

impl Kit {
    /// Draws with the values of `theme` and the conventions of `platform`.
    #[must_use]
    pub const fn new(theme: Theme, platform: Platform) -> Self {
        Self {
            theme,
            platform,
            density: Density::Touch,
            input: Capabilities::Unknown,
            cursor_width: 0.0,
            text_growth: 1.0,
            pose: None,
        }
    }

    /// Applies text enlargement, reduced motion and caret width independently of the palette.
    #[must_use]
    pub fn with_system_settings(mut self, settings: Settings) -> Self {
        if settings.motion == Motion::Reduced {
            self.theme = self.theme.without_motion();
        }
        self.with_text_scale(settings.text_scale())
            .with_cursor_width(settings.cursor_width.map_or(0.0, f32::from))
    }

    /// The kit with a text cursor of at least `width` points.
    #[must_use]
    pub const fn with_cursor_width(self, width: f32) -> Self {
        Self {
            cursor_width: width,
            ..self
        }
    }

    /// The kit with the text of the theme scaled by `factor`; what holds text grows with it.
    #[must_use]
    pub fn with_text_scale(self, factor: f32) -> Self {
        Self {
            theme: self.theme.with_text_scale(factor),
            text_growth: factor.max(1.0),
            ..self
        }
    }

    /// The kit whose components look as if they are in the state `pose`, whatever the user does.
    #[must_use]
    pub fn posed(&self, pose: Pose) -> Self {
        Self {
            pose: Some(pose),
            ..self.clone()
        }
    }

    /// Standard inputs cover live states outside a platform-supplied colour scheme.
    pub(crate) fn uses_standard_inputs(&self) -> bool {
        !self.theme().uses_system_colours() && self.pose().is_none()
    }

    /// The state that the components show whatever the user does.
    pub(crate) const fn pose(&self) -> Option<Pose> {
        self.pose
    }

    /// How much larger than in the theme the text is; at least 1.
    pub(crate) const fn text_growth(&self) -> f32 {
        self.text_growth
    }

    /// The smallest width of the text cursor in points.
    pub(crate) const fn cursor_width(&self) -> f32 {
        self.cursor_width
    }

    /// Prepares `context` for the components: the bundled fonts with `fallbacks` for what they
    /// lack, the theme and the focus indicator.
    ///
    /// Call it before the first frame and again for a kit with another theme or other fonts.
    pub fn install(&self, context: &Context, fallbacks: &[FallbackFont]) {
        font::install_fonts(context, fallbacks);
        style::apply_theme(context, self);
        focus::install(context);
    }

    /// The theme the components draw with.
    #[must_use]
    pub const fn theme(&self) -> &Theme {
        &self.theme
    }

    /// The platform whose conventions the components follow.
    #[must_use]
    pub const fn platform(&self) -> Platform {
        self.platform
    }

    /// The colour of `token`.
    #[must_use]
    pub fn colour(&self, token: ColourToken) -> Color32 {
        screen_colour(self.theme.colour(token))
    }

    /// The local ground for an otherwise unreadable safety ink on system colours.
    pub(crate) fn safety_surface(&self, ink: ColourToken) -> Option<Color32> {
        self.theme.safety_surface(ink).map(screen_colour)
    }

    /// Clips a protected symbol and its backing to the artwork, preserving its hit area.
    pub(crate) fn paint_symbol(
        &self,
        painter: &Painter,
        rect: Rect,
        token: ColourToken,
        draw: impl FnOnce(&Painter, Color32),
    ) {
        if let Some(ink) = self.theme.protected_symbol(token) {
            flieder_egui::symbol::paint(painter, rect, ink, draw);
        } else {
            self.protect(painter, rect, token);
            draw(painter, self.colour(token));
        }
    }

    /// Protects the ink without changing the layout or the input target.
    pub(crate) fn protect(&self, painter: &Painter, rect: Rect, ink: ColourToken) {
        if let Some(ground) = self.safety_surface(ink) {
            painter.rect_filled(rect, CornerRadius::ZERO, ground);
        }
    }

    /// Paints the stop fill and returns its bounds for the state outline.
    pub(crate) fn paint_stop_fill(&self, painter: &Painter, rect: Rect) -> Rect {
        let ink = ColourToken::SafetyStopFill;
        let radius = self.radius(LengthToken::RadiusControl);
        let fill = if let Some(ground) = self.safety_surface(ink) {
            painter.rect_filled(rect, radius, ground);
            rect.shrink(self.length(LengthToken::StrokeContrastBorder))
        } else {
            rect
        };
        painter.rect_filled(fill, radius, self.colour(ink));
        fill
    }

    /// Resolves the saved size against all currently available input devices.
    #[must_use]
    pub const fn with_control_size(self, size: ControlSize, input: InputCapabilities) -> Self {
        self.with_density(
            size_picker::preference(size),
            size_picker::capabilities(input),
        )
    }

    /// Sets the requested density for known simultaneous input capabilities.
    /// Without a capability report the kit keeps touch targets.
    #[must_use]
    pub const fn with_density(self, preference: DensityPreference, input: Capabilities) -> Self {
        // ADR-0073 allows a smaller target only when every pointer is precise.
        let density = if matches!(input, Capabilities::Precise) {
            preference.resolve(input, Density::Comfortable)
        } else {
            Density::Touch
        };
        Self {
            density,
            input,
            ..self
        }
    }

    /// The inset inside a field or table cell, independent of the gap between controls.
    pub(crate) fn inset(&self) -> f32 {
        self.theme.length(LengthToken::Space2).get()
    }

    /// The length of `token` in points.
    #[must_use]
    pub fn length(&self, token: LengthToken) -> f32 {
        let length = self.theme.length(token).get();
        if matches!(
            token,
            LengthToken::SizeTargetMin | LengthToken::SizeRowDense | LengthToken::SizeControl
        ) {
            let extra = (length - Density::Comfortable.target()).max(0.0);
            let role = if token == LengthToken::SizeControl {
                ControlRole::Action
            } else {
                ControlRole::TableRow
            };
            self.density.size(role).target + extra
        } else if token == LengthToken::Space2 {
            self.density.gap()
        } else {
            length
        }
    }

    /// The font of `token`.
    #[must_use]
    pub fn font(&self, token: TextToken) -> FontId {
        font::font_id(self.theme.text_style(token))
    }

    /// A line of this width and colour.
    #[must_use]
    pub fn stroke(&self, width: LengthToken, colour: ColourToken) -> Stroke {
        Stroke::new(self.length(width), self.colour(colour))
    }

    /// The outline of a surface that lies above others for a while.
    pub(crate) fn transient_border(&self, colour: ColourToken) -> Stroke {
        let width = match self.theme.mode() {
            Mode::HighContrast => LengthToken::StrokeContrastBorder,
            Mode::Light | Mode::Dark => LengthToken::StrokeControl,
        };
        self.stroke(width, colour)
    }

    pub(crate) fn radius(&self, token: LengthToken) -> CornerRadius {
        CornerRadius::from(self.length(token))
    }

    /// The duration of `token` in seconds.
    #[must_use]
    pub fn seconds(&self, token: DurationToken) -> f32 {
        self.theme.duration(token).as_secs_f32()
    }
}

/// `colour` as egui draws it.
#[must_use]
pub fn screen_colour(colour: Colour) -> Color32 {
    let Colour {
        red,
        green,
        blue,
        alpha,
    } = colour;
    Color32::from_rgba_unmultiplied(red, green, blue, alpha)
}
