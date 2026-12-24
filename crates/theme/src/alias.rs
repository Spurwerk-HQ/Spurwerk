// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The former names of tokens, which older themes may still use (ADR-0010 rule 9).

use std::borrow::Cow;

use toml::de::DeValue;

use crate::token_file::Entry;
use crate::token_file::ThemePlace;

/// The former name of a token and its present one, whose meaning is the same.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Alias {
    pub(crate) former: &'static str,
    pub(crate) present: &'static str,
}

/// The names of the released token schema that are out of use.
pub(crate) const ALIASES: &[Alias] = &[];

/// A former name in a theme.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormerName {
    /// The name that the theme uses.
    pub former: &'static str,
    /// The name of the token now.
    pub present: &'static str,
    /// Where it stands.
    pub place: ThemePlace,
}

/// The names of `entry` as they are now.
pub(crate) struct Present<'a> {
    /// The token that it sets.
    pub(crate) name: String,
    /// The value, which may name another token.
    pub(crate) value: Cow<'a, DeValue<'a>>,
}

/// Puts the present names in the place of the former ones in `entry` and notes them in `found`.
pub(crate) fn present<'a>(
    entry: &'a Entry<'a>,
    aliases: &[Alias],
    found: &mut Vec<FormerName>,
) -> Present<'a> {
    let mut find = |name: &str| {
        let alias = aliases.iter().find(|alias| alias.former == name)?;
        found.push(FormerName {
            former: alias.former,
            present: alias.present,
            place: entry.place(),
        });
        Some(alias.present)
    };
    let name = entry.name();
    let name = find(&name).map_or(name, str::to_owned);
    let value = match entry.value.as_str().and_then(&mut find) {
        Some(present) => Cow::Owned(DeValue::String(Cow::Borrowed(present))),
        None => Cow::Borrowed(entry.value),
    };
    Present { name, value }
}
