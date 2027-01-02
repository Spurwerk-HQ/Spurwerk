// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a language pack says about itself.

use serde::Deserialize;
use serde::de::DeserializeOwned;
use spwk_ports_storage::api::is_portable;
use spwk_shared_kernel::api::TomlTooDeep;
use spwk_shared_kernel::api::check_toml_depth;
use spwk_shared_kernel::api::is_blank;
use spwk_shared_kernel::api::is_plain_line;
use unic_langid::LanguageIdentifier;

use crate::convention::Conventions;
use crate::error;
use crate::error::LanguageError;
use crate::error::LanguageProblem;
use crate::limit::MAX_FALLBACKS;
use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_LICENCE_CHARS;
use crate::limit::MAX_NAME_CHARS;
use crate::pack::CatalogueFile;

/// The name of the manifest in every language pack.
pub const MANIFEST_NAME: &str = "language.toml";

/// The version of what a language pack holds.
pub const PACK_SCHEMA: u32 = 1;

/// What `language.toml` says about a language.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Manifest {
    /// The version of the format, 1 when the manifest names none.
    #[serde(default = "first_schema")]
    pub schema: u32,
    /// The BCP 47 tag.
    pub tag: String,
    /// The language's name in itself.
    pub native_name: String,
    /// The language's name in English.
    pub english_name: String,
    /// Tags of the languages that give the messages this one lacks, first the nearest.
    #[serde(default)]
    pub fallback: Vec<String>,
    /// The pack's own version.
    pub version: String,
    /// The licence as an SPDX expression.
    pub licence: String,
    /// How the language writes numbers and dates.
    pub formats: Conventions,
    /// The font for characters that the bundled fonts lack.
    pub font: Option<FontChoice>,
}

/// A font that a language names.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "FontTable")]
pub enum FontChoice {
    /// The font family with this name, if the system has it.
    System(String),
    /// A font in the pack.
    File {
        /// The name of the font file.
        name: String,
        /// The name of the file with its licence, which allows to pass the font on.
        licence: String,
    },
}

/// The table `font` as it is written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct FontTable {
    system: Option<String>,
    file: Option<String>,
    licence_file: Option<String>,
}

impl TryFrom<FontTable> for FontChoice {
    type Error = &'static str;

    fn try_from(table: FontTable) -> Result<Self, Self::Error> {
        let choice = match (table.system, table.file, table.licence_file) {
            (Some(name), None, None) if is_shown(&name) => Self::System(name),
            (None, Some(name), Some(licence)) if is_shown(&name) && is_shown(&licence) => {
                Self::File { name, licence }
            }
            _ => return Err("expected either `system` or `file` with `licence-file`"),
        };
        Ok(choice)
    }
}

/// The part of a manifest that every version of the format has.
#[derive(Deserialize)]
struct Format {
    #[serde(default = "first_schema")]
    schema: u32,
}

/// The version of a manifest that names none.
const fn first_schema() -> u32 {
    1
}

/// Reads the manifest and checks what the program shows of it.
pub(crate) fn parse(text: &str) -> Result<Manifest, LanguageError> {
    if text.len() > MAX_FILE_BYTES {
        return Err(at(text, 0, LanguageProblem::FileTooLarge));
    }
    check_toml_depth(text.as_bytes()).map_err(|TomlTooDeep { line }| {
        error::at_line(MANIFEST_NAME, line, LanguageProblem::ManifestTooDeep)
    })?;
    let format: Format = read(text)?;
    if format.schema != PACK_SCHEMA {
        return Err(wrong(text, "a language pack of schema 1"));
    }
    let manifest: Manifest = read(text)?;
    if !is_tag(&manifest.tag) || !is_usual(&manifest.tag) {
        return Err(wrong_tag(text));
    }
    if manifest.fallback.len() > MAX_FALLBACKS || !manifest.fallback.iter().all(|tag| is_tag(tag)) {
        return Err(wrong(text, "at most 8 tags of fallback languages"));
    }
    if ![&manifest.native_name, &manifest.english_name]
        .into_iter()
        .all(|name| is_shown(name))
    {
        return Err(wrong(text, "names of 1 to 64 characters in one line"));
    }
    if !is_plain_line(&manifest.version, MAX_NAME_CHARS) {
        return Err(wrong(
            text,
            "a version of at most 64 characters in one line",
        ));
    }
    if !is_plain_line(&manifest.licence, MAX_LICENCE_CHARS) {
        return Err(wrong(
            text,
            "a licence of at most 256 characters in one line",
        ));
    }
    manifest
        .formats
        .check()
        .map_err(|expected| wrong(text, expected))?;
    Ok(manifest)
}

fn read<T: DeserializeOwned>(text: &str) -> Result<T, LanguageError> {
    toml::from_str(text).map_err(|error| {
        let offset = error.span().map_or(0, |span| span.start);
        at(text, offset, error::syntax(error.message()))
    })
}

/// Whether `name` shows something and can be shown as it is.
fn is_shown(name: &str) -> bool {
    !is_blank(name) && is_plain_line(name, MAX_NAME_CHARS)
}

/// Whether `tag` has the characters of a language tag and can name a folder on every platform.
fn is_tag(tag: &str) -> bool {
    let is_part = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    tag.len() <= MAX_NAME_CHARS && tag.bytes().all(is_part) && is_portable(tag)
}

/// Whether `tag` is a language tag in its usual form.
fn is_usual(tag: &str) -> bool {
    let parsed = tag.parse::<LanguageIdentifier>();
    parsed.is_ok_and(|parsed| parsed == tag)
}

/// The refusal of a manifest whose tag is none.
pub(crate) fn wrong_tag(text: &str) -> LanguageError {
    wrong(
        text,
        "a BCP 47 language tag as it is usually written, such as `de-AT`, that every platform allows as \
         the name of a folder",
    )
}

fn wrong(text: &str, expected: &'static str) -> LanguageError {
    at(text, 0, LanguageProblem::Value(expected))
}

fn at(text: &str, offset: usize, problem: LanguageProblem) -> LanguageError {
    let file = CatalogueFile {
        name: MANIFEST_NAME,
        text,
    };
    error::at(&file, offset, problem)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = include_str!("../languages/de-DE/language.toml");

    fn font(table: &str) -> Result<Option<FontChoice>, LanguageError> {
        parse(&format!("{MANIFEST}\n[font]\n{table}")).map(|manifest| manifest.font)
    }

    #[test]
    fn a_font_is_of_the_system_or_a_file_with_its_licence() {
        assert_eq!(parse(MANIFEST).unwrap().font, None);
        let system = FontChoice::System("Noto Sans Georgian".to_owned());
        assert_eq!(font("system = \"Noto Sans Georgian\""), Ok(Some(system)));
        let file = FontChoice::File {
            name: "a.ttf".to_owned(),
            licence: "OFL.txt".to_owned(),
        };
        let table = "file = \"a.ttf\"\nlicence-file = \"OFL.txt\"";
        assert_eq!(font(table), Ok(Some(file)));
        for wrong in [
            "",
            "file = \"a.ttf\"",
            "system = \"\"",
            "system = \"A\"\nfile = \"a.ttf\"\nlicence-file = \"OFL.txt\"",
            "colour = 1",
            "system = \"Noto\\nSans\"",
            "file = \"a\\u202E.ttf\"\nlicence-file = \"OFL.txt\"",
            "file = \"a.ttf\"\nlicence-file = \"OFL\\u0007.txt\"",
        ] {
            assert!(font(wrong).is_err(), "{wrong}");
        }
    }
}
