// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A theme with a value for every token.

use std::time::Duration;

use flieder_design::Mode as BrandMode;
use flieder_design::Palette;

use crate::colour::Colour;
use crate::error::ThemeError;
use crate::manifest::Mode;
use crate::token::ColourToken;
use crate::token::Colours;
use crate::token::DurationToken;
use crate::token::Durations;
use crate::token::EasingToken;
use crate::token::Easings;
use crate::token::LengthToken;
use crate::token::Lengths;
use crate::token::PatternToken;
use crate::token::Patterns;
use crate::token::TextStyles;
use crate::token::TextToken;
use crate::token_settings::TokenSettings;
use crate::value::DashPattern;
use crate::value::Dip;
use crate::value::Easing;
use crate::value::TextStyle;

/// The values of every token.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    mode: Mode,
    colours: Colours<Colour>,
    lengths: Lengths<Dip>,
    text_styles: TextStyles<TextStyle>,
    patterns: Patterns<DashPattern>,
    durations: Durations<Duration>,
    easings: Easings<Easing>,
}

impl Theme {
    /// Gives every token the value that `settings` lead to.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError`] when a token has no value or its references do not end.
    pub(crate) fn resolve(mode: Mode, settings: &TokenSettings) -> Result<Self, ThemeError> {
        Ok(Self {
            mode,
            colours: Colours::try_from_fn(|token| settings.colours.resolve(token))?,
            lengths: Lengths::try_from_fn(|token| settings.lengths.resolve(token))?,
            text_styles: TextStyles::try_from_fn(|token| settings.text_styles.resolve(token))?,
            patterns: Patterns::try_from_fn(|token| settings.patterns.resolve(token))?,
            durations: Durations::try_from_fn(|token| settings.durations.resolve(token))?,
            easings: Easings::try_from_fn(|token| settings.easings.resolve(token))?,
        })
    }

    /// What the theme is made for.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// Whether text is darker than the window behind it.
    #[must_use]
    pub fn is_light(&self) -> bool {
        let black = Colour::opaque(0, 0, 0);
        let [ground, text] = [ColourToken::SurfaceWindow, ColourToken::TextPrimary]
            .map(|token| self.colour(token).contrast_on(black));
        ground > text
    }

    /// The matching Flieder mode when all shared roles agree with its palette.
    #[must_use]
    pub fn brand_mode(&self) -> Option<BrandMode> {
        let mode = match self.mode {
            Mode::Light => BrandMode::Light,
            Mode::Dark => BrandMode::Dark,
            Mode::HighContrast if self.is_light() => BrandMode::LightContrast,
            Mode::HighContrast => BrandMode::DarkContrast,
        };
        let p = Palette::brand(mode);
        let roles = [
            (ColourToken::SurfaceWindow, p.canvas),
            (ColourToken::SurfacePanel, p.panel),
            (ColourToken::SurfaceSunken, p.control),
            (ColourToken::SelectionFill, p.selection),
            (ColourToken::TextPrimary, p.text),
            (ColourToken::TextSecondary, p.secondary),
            (ColourToken::BorderControl, p.border),
            (ColourToken::TextLink, p.accent),
            (ColourToken::AccentFill, p.accent_fill),
            (ColourToken::AccentOnFill, p.on_accent),
            (ColourToken::StatusWarningText, p.warning),
            (ColourToken::StatusErrorText, p.error),
            (ColourToken::StatusSuccessText, p.success),
        ];
        roles
            .into_iter()
            .all(|(role, rgb)| self.colour(role) == Colour::opaque(rgb.red, rgb.green, rgb.blue))
            .then_some(mode)
    }

    /// The colour of `token`.
    #[must_use]
    pub fn colour(&self, token: ColourToken) -> Colour {
        self.colours.get(token)
    }

    /// The length of `token`.
    #[must_use]
    pub fn length(&self, token: LengthToken) -> Dip {
        self.lengths.get(token)
    }

    /// The text style of `token`.
    #[must_use]
    pub fn text_style(&self, token: TextToken) -> TextStyle {
        self.text_styles.get(token)
    }

    /// The line pattern of `token`.
    #[must_use]
    pub fn pattern(&self, token: PatternToken) -> DashPattern {
        self.patterns.get(token)
    }

    /// The duration of `token`.
    #[must_use]
    pub fn duration(&self, token: DurationToken) -> Duration {
        self.durations.get(token)
    }

    /// The curve of `token`.
    #[must_use]
    pub fn easing(&self, token: EasingToken) -> Easing {
        self.easings.get(token)
    }
}
