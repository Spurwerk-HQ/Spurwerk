// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A theme with a value for every token.

use std::convert::Infallible;
use std::time::Duration;

use flieder_design::ControlColours;
use flieder_design::Mode as BrandMode;
use flieder_design::Palette;
use flieder_design::SymbolInk;

use crate::colour::Colour;
use crate::contrast::SAFETY_TOKENS;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SafetySurface {
    Fill(Colour),
    Symbol(SymbolInk),
}

/// The values of every token.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    mode: Mode,
    portable: Option<(Palette, ControlColours)>,
    /// Only platform palettes need local grounds for otherwise unreadable safety colours.
    system_surfaces: Option<[Option<SafetySurface>; SAFETY_TOKENS.len()]>,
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
            system_surfaces: None,
            portable: None,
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

    /// The theme with text `factor` times as large, though never below the text floor (design
    /// system 04 §6), and with room for it in controls and rows.
    #[must_use]
    pub fn with_text_scale(&self, factor: f32) -> Self {
        let Ok(text_styles) = TextStyles::try_from_fn(|token| {
            Ok::<_, Infallible>(self.text_style(token).scaled(factor))
        });
        let line = |styles: &TextStyles<TextStyle>| styles.get(TextToken::Body).line_height.get();
        let growth = line(&text_styles) - line(&self.text_styles);
        let smallest = self.length(LengthToken::SizeTargetMin).get();
        let Ok(lengths) = Lengths::try_from_fn(|token| {
            let length = self.length(token);
            let scaled = if matches!(token, LengthToken::SizeControl | LengthToken::SizeRowDense) {
                (length.get() + growth).max(smallest)
            } else if token == LengthToken::SizeSafetyMin {
                let safety = text_styles.get(TextToken::Safety).line_height;
                length.get().max(safety.get())
            } else {
                length.get()
            };
            Ok::<_, Infallible>(Dip::new(scaled))
        });
        Self {
            lengths,
            text_styles,
            ..self.clone()
        }
    }

    /// The theme in which nothing moves (design system 06 §4).
    #[must_use]
    pub fn without_motion(&self) -> Self {
        let Ok(durations) = Durations::try_from_fn(|token| {
            Ok::<_, Infallible>(match token {
                DurationToken::MotionInstant
                | DurationToken::MotionFast
                | DurationToken::MotionNormal
                | DurationToken::MotionSlow => Duration::ZERO,
                DurationToken::DelayTooltip | DurationToken::DelayToast => self.duration(token),
            })
        });
        Self {
            durations,
            ..self.clone()
        }
    }

    pub(crate) fn with_system_surfaces(
        mut self,
        surfaces: [Option<SafetySurface>; SAFETY_TOKENS.len()],
    ) -> Self {
        self.system_surfaces = Some(surfaces);
        self
    }

    /// Whether the platform supplies the colours, including the highlight for hover outlines.
    #[must_use]
    pub const fn uses_system_colours(&self) -> bool {
        self.system_surfaces.is_some()
    }

    /// The backing actually painted below a protected safety colour.
    #[must_use]
    pub fn safety_surface(&self, token: ColourToken) -> Option<Colour> {
        if token == ColourToken::SafetyStopFill
            && !self.uses_system_colours()
            && self.colour(ColourToken::SurfacePanel).opaque_rgb()
                == Some(Palette::brand(BrandMode::Dark).panel)
        {
            let header = Palette::brand(BrandMode::Dark).workspace().header;
            return Some(Colour::opaque(header.red, header.green, header.blue));
        }
        match self.protection(token)? {
            SafetySurface::Fill(ground) => Some(ground),
            SafetySurface::Symbol(symbol) => {
                let rgb = symbol.backing()?;
                Some(Colour::opaque(rgb.red, rgb.green, rgb.blue))
            }
        }
    }

    /// Approved non-text ink and local backing, if a system surface needs protection.
    #[must_use]
    pub fn protected_symbol(&self, token: ColourToken) -> Option<SymbolInk> {
        match self.protection(token)? {
            SafetySurface::Fill(_) => None,
            SafetySurface::Symbol(symbol) => Some(symbol),
        }
    }

    fn protection(&self, token: ColourToken) -> Option<SafetySurface> {
        let surfaces = self.system_surfaces.as_ref()?;
        let place = SAFETY_TOKENS.iter().position(|ink| *ink == token)?;
        surfaces.get(place).copied().flatten()
    }

    /// Flieder's mode for the resolved background and contrast, including custom themes.
    #[must_use]
    pub fn display_mode(&self) -> BrandMode {
        match self.mode {
            Mode::Light => BrandMode::Light,
            Mode::Dark => BrandMode::Dark,
            Mode::HighContrast if self.is_light() => BrandMode::LightContrast,
            Mode::HighContrast => BrandMode::DarkContrast,
        }
    }

    /// Flieder's independent palette and control roles for the selected common mode.
    #[must_use]
    pub const fn portable_colours(&self) -> Option<(Palette, ControlColours)> {
        self.portable
    }

    pub(crate) fn set_portable(&mut self, colours: (Palette, ControlColours)) {
        self.portable = Some(colours);
    }

    /// The matching Flieder mode when all shared roles agree with its palette.
    #[must_use]
    pub fn brand_mode(&self) -> Option<BrandMode> {
        if self.uses_system_colours() {
            return None;
        }
        let mode = self.display_mode();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dark::dark;

    #[test]
    fn larger_text_gets_more_room() {
        let dark = dark().unwrap();
        let large = dark.with_text_scale(2.0);
        let body = large.text_style(TextToken::Body);
        assert_eq!([body.size, body.line_height], [28.0, 40.0].map(Dip::new));
        assert_eq!(large.length(LengthToken::SizeControl), Dip::new(56.0));
        assert_eq!(large.length(LengthToken::SizeRowDense), Dip::new(56.0));
        for token in [LengthToken::Space3, LengthToken::SizeIcon] {
            assert_eq!(large.length(token), dark.length(token), "{}", token.name());
        }
        assert_eq!(dark.with_text_scale(1.0), dark);
    }

    #[test]
    fn the_safety_height_keeps_room_for_platform_text() {
        let dark = dark().unwrap();
        for factor in [0.5, 1.0, 2.0, 2.25, 3.0] {
            let theme = dark.with_text_scale(factor);
            let line = theme.text_style(TextToken::Safety).line_height;
            let height = theme.length(LengthToken::SizeSafetyMin);
            assert!(height >= line, "{height:?} for {line:?} at {factor}");
            assert!(height >= dark.length(LengthToken::SizeSafetyMin));
        }
    }

    #[test]
    fn small_text_stops_at_the_floor() {
        let small = dark().unwrap().with_text_scale(0.5);
        for token in TextToken::ALL {
            let style = small.text_style(*token);
            assert!(style.size >= TextStyle::FLOOR, "{}", token.name());
        }
        assert_eq!(small.text_style(TextToken::Speed).size, Dip::new(16.0));
        assert_eq!(small.length(LengthToken::SizeRowDense), Dip::new(36.0));
    }

    #[test]
    fn without_motion_only_the_delays_stay() {
        let dark = dark().unwrap();
        let still = dark.without_motion();
        for token in DurationToken::ALL {
            let is_delay = token.name().starts_with("delay.");
            let expected = if is_delay {
                dark.duration(*token)
            } else {
                Duration::ZERO
            };
            assert_eq!(still.duration(*token), expected, "{}", token.name());
        }
    }
}
