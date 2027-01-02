// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Numbers inside a message in the language's own form.
//!
//! Fluent's formatter is a plain function that cannot know the language's conventions. It therefore
//! puts each number between two marks from the private use area, and the finished text gets the
//! number's final form.

use std::borrow::Cow;

use fluent_bundle::FluentValue;

use crate::convention::Conventions;

const START: char = '\u{E000}';
const END: char = '\u{E001}';

/// Fluent's formatter: a number between marks, everything else as Fluent writes it.
pub(crate) fn mark<M>(value: &FluentValue<'_>, _memoizer: &M) -> Option<String> {
    let FluentValue::Number(number) = value else {
        return None;
    };
    let decimals = number.options.minimum_fraction_digits.unwrap_or_default();
    Some(format!("{START}{:.decimals$}{END}", number.value))
}

/// Replaces every marked number of `text` by its form in the language.
pub(crate) fn resolve<'a>(text: Cow<'a, str>, conventions: &Conventions) -> Cow<'a, str> {
    if !text.contains(START) {
        return text;
    }
    let mut parts = text.split(START);
    let mut result = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        match part.split_once(END) {
            Some((number, rest)) => {
                result.push_str(&conventions.localise_digits(number));
                result.push_str(rest);
            }
            None => result.push_str(part),
        }
    }
    Cow::Owned(result)
}
