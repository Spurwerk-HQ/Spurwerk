// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a theme is refused.

use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_REFERENCE_DEPTH;
use crate::limit::MAX_TOKEN_FILES;
use crate::limit::MAX_VALUES;

/// Why a theme pack cannot be used.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ThemeError {
    /// A file of the pack is wrong at a known line.
    #[error("{file}:{line}: {problem}")]
    At {
        /// Name of the file in the pack.
        file: String,
        /// Line number, starting at 1.
        line: usize,
        /// What is wrong there.
        problem: ThemeProblem,
    },
    /// The pack holds more token files than allowed.
    #[error("the theme has more than {MAX_TOKEN_FILES} token files")]
    TooManyFiles,
    /// No theme of the chain gives the token a value.
    #[error("`{token}` has no value")]
    Missing {
        /// Name of the token.
        token: &'static str,
    },
    /// The references that start at the token form a circle or are too long.
    #[error("`{token}` refers to other tokens more than {MAX_REFERENCE_DEPTH} times")]
    ReferenceDepth {
        /// Name of the token.
        token: &'static str,
    },
}

/// What is wrong at a place in a theme pack.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ThemeProblem {
    /// The file is larger than allowed.
    #[error("the file is larger than {MAX_FILE_BYTES} bytes")]
    FileTooLarge,
    /// The pack holds more values than allowed.
    #[error("the theme sets more than {MAX_VALUES} values")]
    TooManyValues,
    /// The file is no TOML, or its manifest lacks a field.
    #[error("{0}")]
    Syntax(String),
    /// No token has this name.
    #[error("there is no token `{0}`")]
    UnknownToken(String),
    /// The value refers to a name that no palette entry and no token of its kind has.
    #[error("`{0}` is neither in the palette nor a token of the same kind")]
    UnknownReference(String),
    /// The token is set twice.
    #[error("`{0}` is set twice")]
    Duplicate(String),
    /// The value has the wrong form.
    #[error("expected {0}")]
    Value(&'static str),
}
