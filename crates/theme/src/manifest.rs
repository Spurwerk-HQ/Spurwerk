// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a theme pack says about itself.

use std::collections::BTreeMap;

use serde::Deserialize;
use spwk_ports_storage::api::is_portable;
use spwk_shared_kernel::api::is_plain_line;
use toml::Spanned;

use crate::error;
use crate::error::ThemeError;
use crate::error::ThemeProblem;
use crate::limit::MAX_NAME_CHARS;
use crate::limit::MAX_TEXT_CHARS;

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
    error::check_limits(MANIFEST_NAME, text)?;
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
    if !is_id(&manifest.id) || !manifest.base.as_deref().is_none_or(is_id) {
        return wrong(
            "an ID of 1 to 64 lower-case letters, digits and hyphens that every platform allows as \
             the name of a folder",
        );
    }
    if !manifest
        .name
        .iter()
        .all(|(tag, name)| is_name(tag) && is_name(name))
    {
        return wrong("names of 1 to 64 characters in one line");
    }
    if !is_plain_line(&manifest.version, MAX_NAME_CHARS) {
        return wrong("a version of at most 64 characters in one line");
    }
    let is_text = |text| is_plain_line(text, MAX_TEXT_CHARS);
    if !is_text(&manifest.author) || !is_text(&manifest.licence) {
        return wrong("an author and a licence of at most 256 characters in one line");
    }
    Ok(manifest)
}

fn is_id(id: &str) -> bool {
    let is_part = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    id.len() <= MAX_NAME_CHARS && id.bytes().all(is_part) && is_portable(id)
}

fn is_name(name: &str) -> bool {
    !name.is_empty() && is_plain_line(name, MAX_NAME_CHARS)
}

#[cfg(test)]
mod tests {
    use crate::limit::MAX_FILE_BYTES;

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
            ("en-GB = \"Test\"", "en-GB = \"Te\\u202est\""),
            ("en-GB = \"Test\"", "\"en\\u202e\" = \"Test\""),
            ("version = \"1.0.0\"", "version = \"1\\n\""),
            ("author = \"Someone\"", "author = \"\\u2066Someone\""),
            ("licence = \"MIT\"", "licence = \"\\u0000\""),
        ] {
            let manifest = MANIFEST.replace(old, new);
            assert_ne!(manifest, MANIFEST, "{old}");
            assert!(parse(&manifest).is_err(), "{manifest}");
        }
    }

    #[test]
    fn every_text_has_a_largest_length() {
        for (field, largest) in [
            ("version", MAX_NAME_CHARS),
            ("author", MAX_TEXT_CHARS),
            ("licence", MAX_TEXT_CHARS),
            ("base", MAX_NAME_CHARS),
        ] {
            let text = |length: usize| {
                let lines = MANIFEST.lines();
                let lines = lines.filter(|line| !line.starts_with(field));
                let lines: Vec<_> = lines.collect();
                format!("{field} = \"{}\"\n{}", "x".repeat(length), lines.join("\n"))
            };
            assert!(parse(&text(largest)).is_ok(), "{field}");
            assert!(parse(&text(largest + 1)).is_err(), "{field}");
        }
    }

    #[test]
    fn an_id_names_a_folder_on_every_platform() {
        for id in ["con", "aux", "nul", "com1", "lpt9"] {
            let manifest = MANIFEST.replace("id = \"test\"", &format!("id = \"{id}\""));
            assert!(parse(&manifest).is_err(), "{id}");
        }
    }

    #[test]
    fn a_base_is_named_by_its_id() {
        for base in ["", "../dark", "Dark", "con"] {
            let manifest = format!("base = \"{base}\"\n{MANIFEST}");
            assert!(parse(&manifest).is_err(), "{base}");
        }
    }

    #[test]
    fn a_message_quotes_a_name_with_escapes_and_cut() {
        let long = "x".repeat(MAX_FILE_BYTES / 2);
        for name in ["\\u001b[2J\\u202e", &long] {
            let error = parse(&format!("\"{name}\" = 1\n{MANIFEST}")).unwrap_err();
            let error = error.to_string();
            assert!(
                is_plain_line(&error, 2 * MAX_TEXT_CHARS),
                "{}",
                error.escape_debug()
            );
        }
    }
}
