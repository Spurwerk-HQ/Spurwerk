// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading a language pack: its manifest and its message files.

use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use serde::Deserialize;

use crate::convention::Conventions;
use crate::error::LanguageError;
use crate::number_mark;

const MANIFEST_NAME: &str = "language.toml";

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
}

/// A language pack that was read.
pub struct Pack {
    manifest: Manifest,
    bundle: FluentBundle<FluentResource>,
}

impl Pack {
    /// Reads a pack.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError`] with file and line of the first problem.
    pub fn parse(source: &PackSource<'_>) -> Result<Self, LanguageError> {
        let manifest: Manifest = toml::from_str(source.manifest).map_err(|error| {
            let offset = error.span().map_or(0, |span| span.start);
            error_at(MANIFEST_NAME, source.manifest, offset, error.message())
        })?;
        let Ok(tag) = manifest.tag.parse() else {
            let problem = "the tag is no BCP 47 language tag";
            return Err(error_at(MANIFEST_NAME, source.manifest, 0, problem));
        };
        let mut bundle = FluentBundle::new_concurrent(vec![tag]);
        // egui has no bidirectional algorithm and would draw the isolation characters as boxes.
        bundle.set_use_isolating(false);
        bundle.set_formatter(Some(number_mark::mark));
        for file in source.catalogue {
            add_file(&mut bundle, file)?;
        }
        Ok(Self { manifest, bundle })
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

fn add_file(
    bundle: &mut FluentBundle<FluentResource>,
    file: &CatalogueFile<'_>,
) -> Result<(), LanguageError> {
    let resource = FluentResource::try_new(file.text.to_owned()).map_err(|(_, errors)| {
        let first = errors.first();
        let offset = first.map_or(0, |error| error.pos.start);
        let problem = first.map_or_else(String::new, ToString::to_string);
        error_at(file.name, file.text, offset, &problem)
    })?;
    bundle.add_resource(resource).map_err(|errors| {
        let problem = errors.first().map_or_else(String::new, ToString::to_string);
        error_at(file.name, file.text, 0, &problem)
    })
}

fn error_at(file: &str, text: &str, offset: usize, problem: &str) -> LanguageError {
    let before = text.bytes().take(offset);
    LanguageError::At {
        file: file.to_owned(),
        line: 1 + before.filter(|byte| *byte == b'\n').count(),
        problem: problem.to_owned(),
    }
}
