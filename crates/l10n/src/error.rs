// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a language cannot be used.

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
        problem: String,
    },
    /// No pack has this language tag.
    #[error("there is no language pack `{0}`")]
    UnknownLanguage(String),
}
