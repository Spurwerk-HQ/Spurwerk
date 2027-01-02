// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading a language pack: its manifest and its message files.

use std::collections::HashSet;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;

use flieder_i18n::Builtins;
use flieder_i18n::Catalogue;
use flieder_i18n::Error;
use flieder_i18n::Options;
use flieder_i18n::SharedLabels;

use crate::direction;
use crate::error;
use crate::error::LanguageError;
use crate::error::LanguageProblem;
use crate::expansion;
use crate::limit::MAX_CATALOGUE_FILES;
use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_MESSAGES;
use crate::manifest;
use crate::manifest::Manifest;
use crate::number_mark;
use crate::outline;

/// The texts of a language pack.
#[derive(Clone, Copy, Debug)]
pub struct PackSource<'a> {
    /// The text of `language.toml`.
    pub manifest: &'a str,
    /// The files with the messages.
    pub catalogue: &'a [CatalogueFile<'a>],
}

/// One Fluent file.
#[derive(Clone, Copy, Debug)]
pub struct CatalogueFile<'a> {
    /// The name that error messages use.
    pub name: &'a str,
    /// The text, in Fluent Syntax 1.0.
    pub text: &'a str,
}

/// A language pack that was read.
pub struct Pack {
    manifest: Manifest,
    catalogue: Catalogue,
    /// The IDs of the messages, without the terms.
    ids: Vec<String>,
    /// The IDs of the messages and terms that take too much work to format.
    overgrown: HashSet<String>,
    has_right_to_left_text: bool,
}

impl Pack {
    /// Reads a pack within fixed limits for size, count and depth.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError`] with file and line of the first problem.
    pub fn parse(source: &PackSource<'_>) -> Result<Self, LanguageError> {
        let manifest = manifest::parse(source.manifest)?;
        if source.catalogue.len() > MAX_CATALOGUE_FILES {
            return Err(LanguageError::TooManyFiles);
        }
        let mut ids = Vec::new();
        let mut has_right_to_left_text = direction::has_right_to_left(&manifest.native_name);
        let mut count = 0;
        let mut patterns = Vec::new();
        for file in source.catalogue {
            if file.text.len() > MAX_FILE_BYTES {
                return Err(error::at(file, 0, LanguageProblem::FileTooLarge));
            }
            let found = outline::read(file.text)
                .map_err(|(offset, problem)| error::at(file, offset, problem))?;
            let names = found.iter().map(|pattern| pattern.name);
            let entries = names.filter(|name| name.is_value()).map(|name| name.entry);
            count += entries.clone().count();
            if count > MAX_MESSAGES {
                return Err(error::at(file, 0, LanguageProblem::TooManyMessages));
            }
            let messages = entries.filter(|id| !id.starts_with('-'));
            ids.extend(messages.map(str::to_owned));
            patterns.extend(found);
            let mut lines = file.text.lines().filter(|line| !line.starts_with('#'));
            has_right_to_left_text |= lines.any(direction::has_right_to_left);
        }
        let overgrown = expansion::overgrown(&patterns);
        Ok(Self {
            catalogue: catalogue(source, &manifest.tag)?,
            manifest,
            ids,
            overgrown: overgrown.map(str::to_owned).collect(),
            has_right_to_left_text,
        })
    }

    /// Whether a text runs from right to left, which the program cannot show in the right order.
    #[must_use]
    pub const fn has_right_to_left_text(&self) -> bool {
        self.has_right_to_left_text
    }

    /// The IDs of the messages.
    pub(crate) fn ids(&self) -> &[String] {
        &self.ids
    }

    /// Whether the pack has a text for the message `id` that takes little work to format.
    pub(crate) fn has_text(&self, id: &str) -> bool {
        let is_message = !id.starts_with('-') && self.catalogue.location(id).is_some();
        is_message && !self.overgrown.contains(id)
    }

    /// What the pack says about itself.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub(crate) fn catalogue(&self) -> &Catalogue {
        &self.catalogue
    }
}

/// Builds the product namespace from preflighted in-memory resources.
fn catalogue(source: &PackSource<'_>, tag: &str) -> Result<Catalogue, LanguageError> {
    // egui would display directional isolates as missing glyphs.
    let options = Options {
        isolate: false,
        formatter: Some(number_mark::mark),
        fallback: None,
    };
    let mut loader = Catalogue::loader(tag, options)
        .map_err(|_invalid_locale| manifest::wrong_tag(source.manifest))?
        .builtins(Builtins::None)
        .shared_labels(SharedLabels::Separate);
    for file in source.catalogue {
        loader = loader
            .source(file.name, file.text)
            .map_err(|problem| catalogue_error(file.name, problem))?;
    }
    loader
        .finish()
        .map_err(|problem| catalogue_error(manifest::MANIFEST_NAME, problem))
}

fn catalogue_error(default_file: &str, problem: Error) -> LanguageError {
    let Error::Source { path, line, cause } = problem else {
        return error::at_line(default_file, 1, error::syntax(&problem.to_string()));
    };
    let problem = if let Error::ExpansionLimit { id, bytes } = *cause {
        LanguageProblem::ExpansionLimit { id, bytes }
    } else if let Error::ReferenceCycle { id } = *cause {
        LanguageProblem::ReferenceCycle(id)
    } else {
        error::syntax(&cause.to_string())
    };
    error::at_line(&path.to_string_lossy(), line, problem)
}

impl Debug for Pack {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Pack")
            .field("manifest", &self.manifest)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::MAX_TOML_DEPTH;
    use spwk_shared_kernel::api::is_plain_line;

    use super::*;
    use crate::test_pack;
    use crate::value::Number;

    const MANIFEST: &str = "tag = \"de-AT\"\nnative-name = \"Deutsch\"\nenglish-name = \"German\"\n\
                            version = \"1.0.0\"\nlicence = \"MIT\"\n[formats]\n\
                            decimal-separator = \",\"\ngroup-separator = \" \"\n\
                            date = \"dd.MM.yyyy\"\n";

    fn refused(manifest: &str, texts: &[&str]) -> String {
        let file = |text| CatalogueFile {
            name: "a.ftl",
            text,
        };
        let catalogue: Vec<_> = texts.iter().copied().map(file).collect();
        let source = PackSource {
            manifest,
            catalogue: &catalogue,
        };
        Pack::parse(&source).unwrap_err().to_string()
    }

    #[test]
    fn knows_text_that_runs_from_right_to_left() {
        for (text, expected) in [
            ("# \u{5d0}\na = b\n", false),
            ("a = \u{5d0}\n", true),
            ("a =\n    \u{645}\n", true),
        ] {
            let pack = test_pack::pack("he-IL", &[], text);
            assert_eq!(pack.has_right_to_left_text(), expected, "{text}");
        }
    }

    #[test]
    fn a_wrong_pack_is_refused_with_file_line_and_reason() {
        let large = "#".repeat(MAX_FILE_BYTES + 1);
        for (texts, expected) in [
            (&["a = b\nc = { $x"][..], "a.ftl:2: a brace"),
            (&["a = b\nc d\n"], "a.ftl:2: "),
            (&["a = b\n", "a = c\n"], "a.ftl:1: "),
            (&[large.as_str()], "a.ftl:1: the file is larger"),
            (&[""; MAX_CATALOGUE_FILES + 1], "the pack has more than 64"),
        ] {
            let text = refused(MANIFEST, texts);
            assert!(text.starts_with(expected), "{text}");
        }
    }

    #[test]
    fn a_pack_has_a_largest_number_of_messages() {
        let file = |name| {
            let line = |index| format!("{name}{index} = x\n");
            (0..=MAX_MESSAGES / 2).map(line).collect::<String>()
        };
        let text = refused(MANIFEST, &[&file("a"), &file("b")]);
        assert_eq!(text, "a.ftl:1: the pack has more than 20000 messages");
    }

    #[test]
    fn repeated_messages_count_and_are_counted_before_the_file_is_parsed() {
        let repeated = "a=b\n".repeat(MAX_MESSAGES + 1);
        let wrong_at_the_end = format!("{repeated}no message\n");
        for text in [&repeated, &wrong_at_the_end] {
            let text = refused(MANIFEST, &[text]);
            assert_eq!(text, "a.ftl:1: the pack has more than 20000 messages");
        }
    }

    #[test]
    fn a_message_quotes_a_name_with_escapes_and_cut() {
        let long = "x".repeat(MAX_FILE_BYTES / 2);
        for name in ["\\u001b[2J\\u202e", &long] {
            let text = refused(&format!("\"{name}\" = 1\n{MANIFEST}"), &[]);
            assert!(is_plain_line(&text, 400), "{}", text.escape_debug());
        }
    }

    #[test]
    fn a_newer_manifest_is_refused_with_that_reason() {
        let newer = format!("schema = 2\nnew = true\n{MANIFEST}");
        let expected = "language.toml:1: expected a language pack of schema 1";
        assert_eq!(refused(&newer, &[]), expected);
        for same in ["", "schema = 1\n"] {
            let source = PackSource {
                manifest: &format!("{same}{MANIFEST}"),
                catalogue: &[],
            };
            assert_eq!(Pack::parse(&source).unwrap().manifest().tag, "de-AT");
        }
    }

    #[test]
    fn a_manifest_nests_only_so_deep() {
        let deep = format!("{MANIFEST}{}a = 1\n", "a.".repeat(MAX_TOML_DEPTH));
        let expected = "language.toml:10: more than 64 tables and arrays";
        let text = refused(&deep, &[]);
        assert!(text.starts_with(expected), "{text}");
    }

    #[test]
    fn a_number_keeps_its_value_in_every_language() {
        let number = Number {
            value: -1_234_567.5,
            decimals: 1,
        };
        for (decimal, group, expected) in [
            (".", ",", Some("-1,234,567.5")),
            (",", ".", Some("-1.234.567,5")),
            (",", "\u{202f}", Some("-1\u{202f}234\u{202f}567,5")),
            (".", "\u{2019}", Some("-1\u{2019}234\u{2019}567.5")),
            ("\u{66b}", "\u{66c}", Some("-1\u{66c}234\u{66c}567\u{66b}5")),
            (",", "", Some("-1234567,5")),
            ("0", " ", None),
            (",", "0", None),
            (",", "-", None),
            (",", ",", None),
            (",", "\u{202e}", None),
            (",", "  ", None),
            (" ", ".", None),
            ("", ".", None),
        ] {
            let manifest = MANIFEST
                .replace(
                    "group-separator = \" \"",
                    &format!("group-separator = \"{group}\""),
                )
                .replace(
                    "decimal-separator = \",\"",
                    &format!("decimal-separator = \"{decimal}\""),
                );
            let source = PackSource {
                manifest: &manifest,
                catalogue: &[],
            };
            let pack = Pack::parse(&source).ok();
            let text = pack.map(|pack| pack.manifest().formats.format_number(number));
            assert_eq!(text.as_deref(), expected, "{decimal:?} {group:?}");
        }
    }

    #[test]
    fn a_date_shows_year_month_and_day_once_each() {
        for date in [
            "dd.MM",
            "dd.MM.yyyy yyyy",
            "dd.dd.MM.yyyy",
            "1dd.MM.yyyy",
            "dd.MM.yyyy\u{202e}",
        ] {
            let text = refused(&MANIFEST.replace("dd.MM.yyyy", date), &[]);
            assert!(
                text.starts_with("language.toml:1: expected a date"),
                "{text}"
            );
        }
    }

    #[test]
    fn every_text_of_the_manifest_is_checked() {
        let long = |count| "x".repeat(count);
        for (old, new) in [
            ("version = \"1.0.0\"", "version = \"\\u001b[2J\"".to_owned()),
            ("version = \"1.0.0\"", format!("version = \"{}\"", long(65))),
            ("licence = \"MIT\"", "licence = \"\\u202e\"".to_owned()),
            ("licence = \"MIT\"", format!("licence = \"{}\"", long(257))),
            (
                "licence = \"MIT\"",
                "licence = \"MIT\"\nfallback = [\"../de\"]".to_owned(),
            ),
            (
                "licence = \"MIT\"",
                format!("licence = \"MIT\"\nfallback = [\"{}\"]", long(65)),
            ),
            ("\"Deutsch\"", "\"Deut\\u202esch\"".to_owned()),
            ("\"Deutsch\"", "\"\\u200b\"".to_owned()),
            ("\"de-AT\"", "\"con\"".to_owned()),
        ] {
            let manifest = MANIFEST.replace(old, &new);
            assert_ne!(manifest, MANIFEST, "{old}");
            let text = refused(&manifest, &[]);
            assert!(text.starts_with("language.toml:1: expected"), "{text}");
        }
    }

    #[test]
    fn a_wrong_manifest_is_refused_with_its_line() {
        let long = format!("\"{}\"", "x".repeat(65));
        for (old, new, expected) in [
            (
                "\"de-AT\"",
                "\"no tag\"",
                "language.toml:1: expected a BCP 47",
            ),
            (
                "\"de-AT\"",
                "\"DE-at\"",
                "language.toml:1: expected a BCP 47",
            ),
            ("\"Deutsch\"", "\"\"", "language.toml:1: expected names"),
            ("\"Deutsch\"", &long, "language.toml:1: expected names"),
            ("\"dd.MM.yyyy\"", &long, "language.toml:1: expected a date"),
            ("[formats]", "", "language.toml:"),
        ] {
            let text = refused(&MANIFEST.replace(old, new), &[]);
            assert!(text.starts_with(expected), "{text}");
        }
    }
}
