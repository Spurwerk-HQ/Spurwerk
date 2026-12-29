// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a language pack says about itself.

use serde::Deserialize;
use unic_langid::LanguageIdentifier;

use crate::convention::Conventions;
use crate::error;
use crate::error::LanguageError;
use crate::error::LanguageProblem;
use crate::limit::MAX_FALLBACKS;
use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_FORMAT_CHARS;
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
            (Some(name), None, None) if is_text(&name, MAX_NAME_CHARS) => Self::System(name),
            (None, Some(name), Some(licence)) => Self::File { name, licence },
            _ => return Err("expected either `system` or `file` with `licence-file`"),
        };
        Ok(choice)
    }
}

/// Reads the manifest and checks what the program shows of it.
pub(crate) fn parse(text: &str) -> Result<Manifest, LanguageError> {
    if text.len() > MAX_FILE_BYTES {
        return Err(at(text, 0, LanguageProblem::FileTooLarge));
    }
    let manifest: Manifest = toml::from_str(text).map_err(|error| {
        let offset = error.span().map_or(0, |span| span.start);
        let problem = LanguageProblem::Syntax(error.message().to_owned());
        at(text, offset, problem)
    })?;
    let names = [&manifest.native_name, &manifest.english_name];
    if !names.iter().all(|name| is_text(name, MAX_NAME_CHARS)) {
        return Err(wrong(text, "names of 1 to 64 characters in one line"));
    }
    let formats = &manifest.formats;
    let has_formats = is_text(&formats.decimal_separator, MAX_FORMAT_CHARS)
        && (formats.group_separator.is_empty()
            || is_text(&formats.group_separator, MAX_FORMAT_CHARS))
        && is_text(&formats.date, MAX_FORMAT_CHARS);
    if !has_formats {
        return Err(wrong(text, "separators and a date of 1 to 32 characters"));
    }
    if manifest.fallback.len() > MAX_FALLBACKS {
        return Err(wrong(text, "at most 8 fallback languages"));
    }
    let tag = manifest
        .tag
        .parse::<LanguageIdentifier>()
        .map_err(|_invalid_tag| wrong_tag(text))?;
    if tag.to_string() != manifest.tag {
        return Err(wrong_tag(text));
    }
    Ok(manifest)
}

/// The refusal of a manifest whose tag is none.
pub(crate) fn wrong_tag(text: &str) -> LanguageError {
    wrong(
        text,
        "a BCP 47 language tag as it is usually written, such as `de-AT`",
    )
}

fn is_text(value: &str, most_chars: usize) -> bool {
    let count = value.chars().count();
    (1..=most_chars).contains(&count) && !value.chars().any(char::is_control)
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
        ] {
            assert!(font(wrong).is_err(), "{wrong}");
        }
    }
}
