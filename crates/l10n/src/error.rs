// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a language cannot be used.

use crate::limit::MAX_CATALOGUE_FILES;
use crate::limit::MAX_DEPTH;
use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_MESSAGE_BYTES;
use crate::limit::MAX_MESSAGES;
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

impl MessagePlace {
    /// The place at `offset`, in bytes, of `file`.
    pub(crate) fn of(file: &CatalogueFile<'_>, offset: usize) -> Self {
        let before = file.text.bytes().take(offset);
        Self {
            file: file.name.to_owned(),
            line: 1 + before.filter(|byte| *byte == b'\n').count(),
        }
    }
}

/// The refusal of a pack for a problem at `offset`, in bytes, of `file`.
pub(crate) fn at(
    file: &CatalogueFile<'_>,
    offset: usize,
    problem: LanguageProblem,
) -> LanguageError {
    let MessagePlace { file, line } = MessagePlace::of(file, offset);
    LanguageError::At {
        file,
        line,
        problem,
    }
}
