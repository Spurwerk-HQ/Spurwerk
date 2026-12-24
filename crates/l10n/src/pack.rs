// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading a language pack: its manifest and its message files.

use std::collections::BTreeSet;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;

use crate::direction;
use crate::error;
use crate::error::LanguageError;
use crate::error::LanguageProblem;
use crate::error::MessagePlace;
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
    bundle: FluentBundle<FluentResource>,
    /// The IDs of the messages, without the terms.
    ids: Vec<String>,
    has_right_to_left_text: bool,
}

impl Pack {
    /// Reads a pack within fixed limits for size, count and depth.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError`] with file and line of the first problem.
    pub fn parse(source: &PackSource<'_>) -> Result<Self, LanguageError> {
        let reading = Reading::of(source)?;
        match reading.problems.into_iter().next() {
            Some(problem) => Err(problem),
            None => Ok(reading.pack),
        }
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

    /// Whether the pack has a text for the message `id`.
    pub(crate) fn has_text(&self, id: &str) -> bool {
        let message = self.bundle.get_message(id);
        message.is_some_and(|message| message.value().is_some())
    }

    /// What the pack says about itself.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub(crate) fn bundle(&self) -> &FluentBundle<FluentResource> {
        &self.bundle
    }
}

impl Debug for Pack {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Pack")
            .field("manifest", &self.manifest)
            .finish_non_exhaustive()
    }
}

/// A message with its place, as the check compares it with that of the source language.
pub(crate) struct PlacedMessage {
    pub(crate) id: String,
    pub(crate) place: MessagePlace,
    pub(crate) variables: BTreeSet<String>,
}

/// A pack as far as it can be read.
pub(crate) struct Reading {
    pub(crate) pack: Pack,
    /// What is wrong with it, by file and line.
    pub(crate) problems: Vec<LanguageError>,
    /// The messages without the terms.
    pub(crate) messages: Vec<PlacedMessage>,
    /// The first line whose text runs from right to left.
    pub(crate) right_to_left: Option<MessagePlace>,
    /// The names of the messages and terms so far.
    names: BTreeSet<String>,
}

impl Reading {
    /// Reads as much of a pack as its problems allow.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError`] for a wrong manifest and for more files or messages than allowed.
    pub(crate) fn of(source: &PackSource<'_>) -> Result<Self, LanguageError> {
        let manifest = manifest::parse(source.manifest)?;
        if source.catalogue.len() > MAX_CATALOGUE_FILES {
            return Err(LanguageError::TooManyFiles);
        }
        let mut bundle = match manifest.tag.parse() {
            Ok(tag) => FluentBundle::new_concurrent(vec![tag]),
            Err(_) => return Err(manifest::wrong_tag(source.manifest)),
        };
        let mut tags = bundle.locales.iter().map(ToString::to_string);
        if !tags.any(|tag| tag == manifest.tag) {
            return Err(manifest::wrong_tag(source.manifest));
        }
        // egui has no bidirectional algorithm and would draw the isolation characters as boxes.
        bundle.set_use_isolating(false);
        bundle.set_formatter(Some(number_mark::mark));
        let mut reading = Self {
            pack: Pack {
                has_right_to_left_text: direction::has_right_to_left(&manifest.native_name),
                manifest,
                bundle,
                ids: Vec::new(),
            },
            problems: Vec::new(),
            messages: Vec::new(),
            right_to_left: None,
            names: BTreeSet::new(),
        };
        for file in source.catalogue {
            reading.add(file);
            if reading.names.len() > MAX_MESSAGES {
                return Err(error::at(file, 0, LanguageProblem::TooManyMessages));
            }
        }
        reading.pack.has_right_to_left_text |= reading.right_to_left.is_some();
        let ids = reading.messages.iter().map(|message| message.id.clone());
        reading.pack.ids = ids.collect();
        Ok(reading)
    }

    fn add(&mut self, file: &CatalogueFile<'_>) {
        if file.text.len() > MAX_FILE_BYTES {
            let problem = error::at(file, 0, LanguageProblem::FileTooLarge);
            self.problems.push(problem);
            return;
        }
        let entries = match outline::read(file.text) {
            Ok(entries) => entries,
            Err((offset, problem)) => {
                self.problems.push(error::at(file, offset, problem));
                return;
            }
        };
        for entry in entries {
            // The bundle keeps messages and terms under one name.
            let name = entry.id.strip_prefix('-').unwrap_or(entry.id);
            if !self.names.insert(name.to_owned()) {
                let problem = LanguageProblem::Duplicate(entry.id.to_owned());
                self.problems.push(error::at(file, entry.start, problem));
            } else if !entry.id.starts_with('-') {
                self.messages.push(PlacedMessage {
                    id: entry.id.to_owned(),
                    place: MessagePlace::of(file, entry.start),
                    variables: entry.variables.into_iter().map(str::to_owned).collect(),
                });
            }
        }
        self.add_to_bundle(file);
        if self.right_to_left.is_none() {
            self.right_to_left = right_to_left(file);
        }
    }

    /// Hands the texts to the bundle, which a file with problems does not reach.
    fn add_to_bundle(&mut self, file: &CatalogueFile<'_>) {
        let resource = match FluentResource::try_new(file.text.to_owned()) {
            Ok(resource) => resource,
            Err((_, errors)) => {
                self.problems.extend(errors.into_iter().map(|one| {
                    let problem = LanguageProblem::Syntax(one.to_string());
                    error::at(file, one.pos.start, problem)
                }));
                return;
            }
        };
        // The bundle refuses only what stands in the pack twice, which is known with its line.
        if let Err(errors) = self.pack.bundle.add_resource(resource)
            && self.problems.is_empty()
        {
            self.problems.extend(errors.into_iter().map(|one| {
                let problem = LanguageProblem::Syntax(one.to_string());
                error::at(file, 0, problem)
            }));
        }
    }
}

/// The first line of `file` whose text runs from right to left.
fn right_to_left(file: &CatalogueFile<'_>) -> Option<MessagePlace> {
    let runs_left = |line: &str| !line.starts_with('#') && direction::has_right_to_left(line);
    let line = file.text.lines().position(runs_left)?;
    Some(MessagePlace {
        file: file.name.to_owned(),
        line: line + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_pack;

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
            (
                &["a = b\n", "\na = c\n"],
                "a.ftl:2: `a` stands in the pack twice",
            ),
            (
                &["-a = b\na = c\n"],
                "a.ftl:2: `a` stands in the pack twice",
            ),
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
            (
                "\"dd.MM.yyyy\"",
                &long,
                "language.toml:1: expected separators",
            ),
            ("[formats]", "", "language.toml:"),
        ] {
            let text = refused(&MANIFEST.replace(old, new), &[]);
            assert!(text.starts_with(expected), "{text}");
        }
    }
}
