// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a theme file sets a token to.

use std::collections::BTreeMap;
use std::time::Duration;

use toml::Spanned;
use toml::de::DeInteger;
use toml::de::DeValue;

use crate::colour::Colour;
use crate::error;
use crate::error::ThemeError;
use crate::error::ThemeProblem;
use crate::limit::MAX_DURATION;
use crate::limit::MAX_LENGTH;
use crate::limit::MAX_REFERENCE_DEPTH;
use crate::limit::MIN_TEXT_SIZE;
use crate::token::ColourToken;
use crate::token::Token;
use crate::value::ControlPoint;
use crate::value::DashPattern;
use crate::value::Dip;
use crate::value::Easing;
use crate::value::TextStyle;
use crate::value::Typeface;
use crate::value::Weight;

/// The raw colours of one theme by name.
pub(crate) type Palette = BTreeMap<String, Colour>;

/// A value, or the token that has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Setting<T, V> {
    Value(V),
    Token(T),
}

/// The tokens of one kind that a theme sets.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Settings<T, V>(BTreeMap<T, Setting<T, V>>);

impl<T, V> Default for Settings<T, V> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<T: Token, V: Copy> Settings<T, V> {
    /// Sets `token`, or fails when it is set already.
    pub(crate) fn insert(&mut self, token: T, setting: Setting<T, V>) -> Result<(), ThemeProblem> {
        match self.0.insert(token, setting) {
            None => Ok(()),
            Some(_) => Err(ThemeProblem::Duplicate(token.name().to_owned())),
        }
    }

    /// Sets `token` to `value`, whatever it was set to.
    pub(crate) fn replace(&mut self, token: T, value: V) {
        self.0.insert(token, Setting::Value(value));
    }

    /// Takes every token that is not set from `base`.
    pub(crate) fn fill_from(&mut self, base: &Self) {
        for (token, setting) in &base.0 {
            self.0.entry(*token).or_insert(*setting);
        }
    }

    /// The value of `token` at the end of its references.
    pub(crate) fn resolve(&self, token: T) -> Result<V, ThemeError> {
        let mut current = token;
        for _ in 0..=MAX_REFERENCE_DEPTH {
            match self.0.get(&current) {
                None => {
                    return Err(ThemeError::Missing {
                        token: current.name(),
                    });
                }
                Some(Setting::Value(value)) => return Ok(*value),
                Some(Setting::Token(next)) => current = *next,
            }
        }
        Err(ThemeError::ReferenceDepth {
            token: token.name(),
        })
    }
}

/// Reads a colour, the name of a palette entry or the name of a colour token.
pub(crate) fn colour(
    value: &DeValue<'_>,
    palette: &Palette,
) -> Result<Setting<ColourToken, Colour>, ThemeProblem> {
    let entry = value
        .as_str()
        .and_then(|text| text.strip_prefix("palette."))
        .and_then(|name| palette.get(name));
    match entry {
        Some(colour) => Ok(Setting::Value(*colour)),
        None => reference_or(value, raw_colour),
    }
}

/// Reads a colour that is given by its channels.
pub(crate) fn raw_colour(value: &DeValue<'_>) -> Result<Colour, ThemeProblem> {
    value
        .as_str()
        .and_then(Colour::from_hex)
        .ok_or(ThemeProblem::Value("a colour as `#RRGGBB` or `#RRGGBBAA`"))
}

/// Reads the name of a token of the kind `T`, or whatever `read` accepts.
pub(crate) fn reference_or<T: Token, V>(
    value: &DeValue<'_>,
    read: impl FnOnce(&DeValue<'_>) -> Result<V, ThemeProblem>,
) -> Result<Setting<T, V>, ThemeProblem> {
    match value.as_str() {
        Some(name) if !name.starts_with('#') => T::from_name(name)
            .map(Setting::Token)
            .ok_or_else(|| ThemeProblem::UnknownReference(error::quoted_name(name))),
        _ => read(value).map(Setting::Value),
    }
}

/// Reads a decimal number.
fn number(value: &DeValue<'_>) -> Option<f32> {
    let digits = match (value.as_integer(), value.as_float()) {
        (Some(integer), _) if integer.radix() == 10 => integer.as_str(),
        (_, Some(float)) => float.as_str(),
        _ => return None,
    };
    digits.parse().ok()
}

/// Reads a duration in whole milliseconds, up to [`MAX_DURATION`].
pub(crate) fn duration(value: &DeValue<'_>) -> Result<Duration, ThemeProblem> {
    value
        .as_integer()
        .filter(|integer| integer.radix() == 10)
        .and_then(|integer| integer.as_str().parse().ok())
        .map(Duration::from_millis)
        .filter(|duration| *duration <= MAX_DURATION)
        .ok_or(ThemeProblem::Value(
            "a duration from 0 to 10000 milliseconds",
        ))
}

/// Reads the two inner control points of a curve, as `[x1, y1, x2, y2]`.
pub(crate) fn easing(value: &DeValue<'_>) -> Result<Easing, ThemeProblem> {
    const FORM: ThemeProblem =
        ThemeProblem::Value("four numbers from 0 to 1, such as `[0.42, 0, 0.58, 1]`");
    let parts = value.as_array().ok_or(FORM)?;
    let mut numbers = parts
        .iter()
        .map(|part| number(part.get_ref()).filter(|coordinate| (0.0..=1.0).contains(coordinate)));
    let mut next = || numbers.next().flatten().ok_or(FORM);
    let easing = Easing {
        first: ControlPoint {
            time: next()?,
            progress: next()?,
        },
        second: ControlPoint {
            time: next()?,
            progress: next()?,
        },
    };
    if parts.len() == 4 {
        Ok(easing)
    } else {
        Err(FORM)
    }
}

/// Reads a length between 0 and [`MAX_LENGTH`].
pub(crate) fn length(value: &DeValue<'_>) -> Result<Dip, ThemeProblem> {
    number(value)
        .filter(|length| (0.0..=MAX_LENGTH).contains(length))
        .map(Dip::new)
        .ok_or(ThemeProblem::Value("a length from 0 to 1000"))
}

/// Reads a text style, whose four fields are all required.
pub(crate) fn text_style(value: &DeValue<'_>) -> Result<TextStyle, ThemeProblem> {
    const FORM: ThemeProblem =
        ThemeProblem::Value("a text style with `face`, `weight`, `size` and `line-height`");
    let table = value
        .as_table()
        .filter(|table| table.len() == 4)
        .ok_or(FORM)?;
    let field = |name: &str| table.get(name).map(Spanned::get_ref).ok_or(FORM);
    let face = match field("face")?.as_str() {
        Some("sans") => Typeface::Sans,
        Some("mono") => Typeface::Mono,
        _ => return Err(ThemeProblem::Value("the face `sans` or `mono`")),
    };
    let weight = match field("weight")?.as_integer().map(DeInteger::as_str) {
        Some("400") => Weight::Regular,
        Some("600") => Weight::SemiBold,
        _ => return Err(ThemeProblem::Value("the weight 400 or 600")),
    };
    let size = length(field("size")?)?;
    if size < Dip::new(MIN_TEXT_SIZE) {
        return Err(ThemeProblem::Value("a font size of at least 12"));
    }
    let line_height = length(field("line-height")?)?;
    if line_height < size {
        return Err(ThemeProblem::Value(
            "a line height of at least the font size",
        ));
    }
    Ok(TextStyle {
        face,
        weight,
        size,
        line_height,
    })
}

/// Reads a dash and a gap, neither of which is empty.
pub(crate) fn dash_pattern(value: &DeValue<'_>) -> Result<DashPattern, ThemeProblem> {
    const FORM: ThemeProblem = ThemeProblem::Value("a dash and a gap above 0, such as `[9, 6]`");
    let parts = value.as_array().ok_or(FORM)?;
    let mut lengths = parts.iter().map(|part| length(part.get_ref()));
    let (Some(dash), Some(gap), None) = (lengths.next(), lengths.next(), lengths.next()) else {
        return Err(FORM);
    };
    let pattern = DashPattern {
        dash: dash?,
        gap: gap?,
    };
    let nothing = Dip::new(0.0);
    if pattern.dash > nothing && pattern.gap > nothing {
        Ok(pattern)
    } else {
        Err(FORM)
    }
}
