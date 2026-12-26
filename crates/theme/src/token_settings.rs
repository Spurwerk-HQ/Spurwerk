// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a theme sets every kind of token to.

use std::time::Duration;

use toml::de::DeValue;

use crate::colour::Colour;
use crate::error;
use crate::error::ThemeProblem;
use crate::setting;
use crate::setting::Palette;
use crate::setting::Settings;
use crate::token::ColourToken;
use crate::token::DurationToken;
use crate::token::EasingToken;
use crate::token::LengthToken;
use crate::token::PatternToken;
use crate::token::TextToken;
use crate::token::Token;
use crate::value::DashPattern;
use crate::value::Dip;
use crate::value::Easing;
use crate::value::TextStyle;

/// The tokens that a theme sets, by kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TokenSettings {
    pub(crate) colours: Settings<ColourToken, Colour>,
    pub(crate) lengths: Settings<LengthToken, Dip>,
    pub(crate) text_styles: Settings<TextToken, TextStyle>,
    pub(crate) patterns: Settings<PatternToken, DashPattern>,
    pub(crate) durations: Settings<DurationToken, Duration>,
    pub(crate) easings: Settings<EasingToken, Easing>,
}

impl TokenSettings {
    /// Takes every token that is not set from `base`.
    ///
    /// References stay references, so a token of the base follows one that this theme sets.
    pub(crate) fn fill_from(&mut self, base: &Self) {
        self.colours.fill_from(&base.colours);
        self.lengths.fill_from(&base.lengths);
        self.text_styles.fill_from(&base.text_styles);
        self.patterns.fill_from(&base.patterns);
        self.durations.fill_from(&base.durations);
        self.easings.fill_from(&base.easings);
    }

    /// Sets the token `name` to what `value` says.
    pub(crate) fn set(
        &mut self,
        name: &str,
        value: &DeValue<'_>,
        palette: &Palette,
    ) -> Result<(), ThemeProblem> {
        if let Some(token) = ColourToken::from_name(name) {
            return self.colours.insert(token, setting::colour(value, palette)?);
        }
        if let Some(token) = LengthToken::from_name(name) {
            let length = setting::reference_or(value, setting::length)?;
            return self.lengths.insert(token, length);
        }
        if let Some(token) = TextToken::from_name(name) {
            let style = setting::reference_or(value, setting::text_style)?;
            return self.text_styles.insert(token, style);
        }
        if let Some(token) = PatternToken::from_name(name) {
            let pattern = setting::reference_or(value, setting::dash_pattern)?;
            return self.patterns.insert(token, pattern);
        }
        if let Some(token) = DurationToken::from_name(name) {
            let duration = setting::reference_or(value, setting::duration)?;
            return self.durations.insert(token, duration);
        }
        if let Some(token) = EasingToken::from_name(name) {
            let easing = setting::reference_or(value, setting::easing)?;
            return self.easings.insert(token, easing);
        }
        Err(ThemeProblem::UnknownToken(error::quoted_name(name)))
    }
}
