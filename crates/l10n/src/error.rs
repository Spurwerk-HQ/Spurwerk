// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a language cannot be used.

use spwk_shared_kernel::api::LineStarts;
use spwk_shared_kernel::api::MAX_TOML_DEPTH;
use spwk_shared_kernel::api::quoted;

use crate::limit::MAX_CATALOGUE_FILES;
use crate::limit::MAX_DEPTH;
use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_MESSAGE_BYTES;
use crate::limit::MAX_MESSAGES;
use crate::limit::MAX_NAME_CHARS;
use crate::limit::MAX_QUOTED_CHARS;
use crate::pack::CatalogueFile;

/// Why a language pack or a language cannot be used.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum LanguageError {
    /// A file of the pack is wrong at a known line.
    #[error("{file}:{line}: {problem}")]
    At {
        /// Name of the file in the pack.
        file: String,
        /// Line number, starting at 1.
        line: usize,
        /// What is wrong there.
        problem: LanguageProblem,
    },
    /// The pack holds more files with messages than allowed.
    #[error("the pack has more than {MAX_CATALOGUE_FILES} files with messages")]
    TooManyFiles,
    /// No pack has this language tag.
    #[error("there is no language pack `{0}`")]
    UnknownLanguage(String),
}

/// What is wrong at a place in a language pack.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum LanguageProblem {
    /// A named pattern refers back to itself.
    #[error("cyclic Fluent reference in {0}")]
    ReferenceCycle(String),
    /// The expanded source exceeds the catalogue limit.
    #[error("expanded Fluent pattern {id} uses {bytes} bytes")]
    ExpansionLimit {
        /// The identifier of the pattern.
        id: String,
        /// Expanded UTF-8 bytes.
        bytes: usize,
    },
    /// The file is larger than allowed.
    #[error("the file is larger than {MAX_FILE_BYTES} bytes")]
    FileTooLarge,
    /// The pack holds more messages than allowed.
    #[error("the pack has more than {MAX_MESSAGES} messages")]
    TooManyMessages,
    /// The message is longer than allowed.
    #[error("the message is longer than {MAX_MESSAGE_BYTES} bytes")]
    MessageTooLong,
    /// The pack has two messages or terms with this ID.
    #[error("`{0}` stands in the pack twice")]
    Duplicate(String),
    /// Placeables and calls lie deeper in each other than allowed.
    #[error("placeables are nested deeper than {MAX_DEPTH} levels")]
    TooDeep,
    /// Tables and arrays of the manifest lie too deep in one another.
    #[error("more than {MAX_TOML_DEPTH} tables and arrays lie in one another")]
    ManifestTooDeep,
    /// The braces, brackets or quotes of a message do not match.
    #[error("a brace, a bracket or a quote is missing or stands in the wrong place")]
    Unbalanced,
    /// A quoted text has an escape that Fluent does not know.
    #[error(
        "a backslash in quotes has to be followed by one of \\ {{ \" or by u and 4 or U and 6 hexadecimal digits"
    )]
    Escape,
    /// The file is no TOML or no Fluent, or the manifest lacks a field.
    #[error("{0}")]
    Syntax(String),
    /// A value of the manifest has the wrong form.
    #[error("expected {0}")]
    Value(&'static str),
}

/// A line of a file with messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessagePlace {
    /// Name of the file in the pack.
    pub file: String,
    /// Line number, starting at 1.
    pub line: usize,
}

/// The refusal of a pack for a problem at `offset`, in bytes, of `file`.
pub(crate) fn at(
    file: &CatalogueFile<'_>,
    offset: usize,
    problem: LanguageProblem,
) -> LanguageError {
    at_line(
        file.name,
        LineStarts::of(file.text).line_at(offset),
        problem,
    )
}

/// The refusal of a pack for a problem in the line `line` of `file`.
pub(crate) fn at_line(file: &str, line: usize, problem: LanguageProblem) -> LanguageError {
    LanguageError::At {
        file: quoted(file, MAX_NAME_CHARS),
        line,
        problem,
    }
}

/// What a parser says about a file, which may repeat names from it.
pub(crate) fn syntax(message: &str) -> LanguageProblem {
    LanguageProblem::Syntax(quoted(message, MAX_QUOTED_CHARS))
}
