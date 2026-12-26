// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a theme pack says about itself.

use std::collections::BTreeMap;

use serde::Deserialize;
use toml::Spanned;

use crate::error;
use crate::error::ThemeError;
use crate::error::ThemeProblem;
use crate::limit::MAX_NAME_CHARS;

/// The name of the manifest in every theme pack.
pub const MANIFEST_NAME: &str = "theme.toml";

/// The version of the token set that this program knows.
pub const SCHEMA: u32 = 1;

/// What `theme.toml` says about a theme.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Manifest {
    /// Version of the token set the theme was written for.
    pub schema: u32,
    /// The theme's ID.
    pub id: String,
    /// The theme's own version.
    pub version: String,
    /// Names by language tag.
    pub name: BTreeMap<String, String>,
    /// ID of the theme that gives every value this one does not set.
    pub base: Option<String>,
    /// What the theme is made for.
    pub mode: Mode,
    /// Who made the theme.
    pub author: String,
    /// The licence as an SPDX expression.
    pub licence: String,
}

/// What a theme is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// Light surfaces.
    Light,
    /// Dark surfaces.
    Dark,
    /// Text with a contrast of at least 7:1.
    HighContrast,
}

/// Reads the manifest and checks what the program shows of it.
pub(crate) fn parse(text: &str) -> Result<Manifest, ThemeError> {
    error::check_size(MANIFEST_NAME, text)?;
    let manifest: Spanned<Manifest> =
        toml::from_str(text).map_err(|error| error::syntax(MANIFEST_NAME, text, &error))?;
    let manifest = manifest.into_inner();
    let wrong = |expected| {
        let problem = ThemeProblem::Value(expected);
        Err(error::at(MANIFEST_NAME, text, 0, problem))
    };
    if manifest.schema != SCHEMA {
        return wrong("a token set of schema 1");
    }
    if !is_id(&manifest.id) {
        return wrong("an ID of 1 to 64 lower-case letters, digits and hyphens");
    }
    if !manifest.name.values().all(|name| is_name(name)) {
        return wrong("names of 1 to 64 characters in one line");
    }
    Ok(manifest)
}

fn is_id(id: &str) -> bool {
    let is_part = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    (1..=MAX_NAME_CHARS).contains(&id.len()) && id.bytes().all(is_part)
}

fn is_name(name: &str) -> bool {
    let is_short = (1..=MAX_NAME_CHARS).contains(&name.chars().count());
    is_short && !name.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_pack::MANIFEST;

    #[test]
    fn refuses_a_manifest_it_does_not_know() {
        let long = format!("en-GB = \"{}\"", "x".repeat(MAX_NAME_CHARS + 1));
        for (old, new) in [
            ("schema = 1", "schema = 2"),
            ("id = \"test\"\n", ""),
            ("id = \"test\"", "id = \"../test\""),
            ("id = \"test\"", "id = \"\""),
            ("[name]", "script = \"x\"\n[name]"),
            ("en-GB = \"Test\"", "en-GB = \"\""),
            ("en-GB = \"Test\"", &long),
        ] {
            let manifest = MANIFEST.replace(old, new);
            assert_ne!(manifest, MANIFEST);
            assert!(parse(&manifest).is_err(), "{manifest}");
        }
    }
}
