// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every component draws with.

use eframe::egui::Color32;
use eframe::egui::Context;
use eframe::egui::CornerRadius;
use eframe::egui::FontId;
use eframe::egui::Response;
use eframe::egui::Stroke;
use eframe::egui::Ui;
use flieder_egui::Density;
use flieder_egui::design::Input;
use spwk_theme::api::Colour;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::Mode;
use spwk_theme::api::TextToken;
use spwk_theme::api::Theme;

use crate::focus;
use crate::font;
use crate::platform::Platform;
use crate::style;

/// The theme and the platform whose conventions the components follow.
#[derive(Clone, Debug)]
pub struct Kit {
    theme: Theme,
    pub(crate) density: Density,
    platform: Platform,
}

impl Kit {
    /// Draws with the values of `theme` and the conventions of `platform`.
    #[must_use]
    pub const fn new(theme: Theme, platform: Platform) -> Self {
        Self {
            theme,
            platform,
            density: Density::Touch,
        }
    }

    /// Prepares `context` for the components: the bundled fonts, the theme and the focus indicator.
    ///
    /// Call it before the first frame and again for a kit with another theme.
    pub fn install(&self, context: &Context) {
        font::install_fonts(context);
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
        let Colour {
            red,
            green,
            blue,
            alpha,
        } = self.theme.colour(token);
        Color32::from_rgba_unmultiplied(red, green, blue, alpha)
    }

    /// Sets the requested density for known simultaneous input capabilities.
    /// Without a capability report the kit keeps touch targets.
    #[must_use]
    pub const fn with_density(self, preference: Density, input: Input) -> Self {
        Self {
            density: preference.for_input(input),
            ..self
        }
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
            self.density.target() + extra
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

    pub(crate) fn stroke(&self, width: LengthToken, colour: ColourToken) -> Stroke {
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

    /// Whether an element looks as if the pointer is over it.
    #[expect(clippy::unused_self, reason = "the kit decides how a state shows")]
    pub(crate) fn shows_hover(&self, response: &Response) -> bool {
        response.hovered()
    }

    /// Whether an element looks as if the pointer presses it.
    #[expect(clippy::unused_self, reason = "the kit decides how a state shows")]
    pub(crate) fn shows_press(&self, response: &Response) -> bool {
        response.is_pointer_button_down_on() && response.contains_pointer()
    }

    /// Whether an element shows the focus indicator.
    #[expect(clippy::unused_self, reason = "the kit decides how a state shows")]
    pub(crate) fn shows_focus(&self, ui: &Ui, response: &Response) -> bool {
        response.has_focus() && focus::is_visible(ui)
    }

    pub(crate) fn radius(&self, token: LengthToken) -> CornerRadius {
        CornerRadius::from(self.length(token))
    }

    pub(crate) fn seconds(&self, token: DurationToken) -> f32 {
        self.theme.duration(token).as_secs_f32()
    }
}
