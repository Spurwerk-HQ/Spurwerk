// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a theme is refused.

use spwk_shared_kernel::api::LineStarts;
use spwk_shared_kernel::api::MAX_TOML_DEPTH;
use spwk_shared_kernel::api::TomlTooDeep;
use spwk_shared_kernel::api::check_toml_depth;
use spwk_shared_kernel::api::quoted;

use crate::limit::MAX_BASES;
use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_NAME_CHARS;
use crate::limit::MAX_REFERENCE_DEPTH;
use crate::limit::MAX_TEXT_CHARS;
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
    /// Another theme has the same ID.
    #[error("another theme has the ID `{0}`")]
    Taken(String),
    /// The theme that the manifest names as its base cannot be used.
    #[error("its base theme `{0}` is missing, is refused or is based on this one")]
    NoBase(String),
    /// Too many themes lie between this one and the default theme.
    #[error("it has more than {MAX_BASES} base themes")]
    TooManyBases,
    /// A colour that keeps people and trains safe could not be told from what is behind it or from
    /// the colour of an opposite state.
    #[error(
        "`{0}` is unreadable on this theme's surfaces or looks like the colour of another state, \
         and so does that of every base theme"
    )]
    Unreadable(&'static str),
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
    /// Tables and arrays lie too deep in one another.
    #[error("more than {MAX_TOML_DEPTH} tables and arrays lie in one another")]
    TooDeep,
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

/// Refuses a file that is larger or nests deeper than allowed.
pub(crate) fn check_limits(file: &str, text: &str) -> Result<(), ThemeError> {
    if text.len() > MAX_FILE_BYTES {
        return Err(at_line(file, 1, ThemeProblem::FileTooLarge));
    }
    check_toml_depth(text.as_bytes())
        .map_err(|TomlTooDeep { line }| at_line(file, line, ThemeProblem::TooDeep))
}

/// The refusal of a file that the TOML parser does not accept.
pub(crate) fn syntax(file: &str, text: &str, error: &toml::de::Error) -> ThemeError {
    let offset = error.span().map_or(0, |span| span.start);
    let problem = ThemeProblem::Syntax(quoted(error.message(), MAX_TEXT_CHARS));
    at(file, text, offset, problem)
}

/// The refusal of a pack for a problem at `offset`, in bytes, of a file.
pub(crate) fn at(file: &str, text: &str, offset: usize, problem: ThemeProblem) -> ThemeError {
    at_line(file, LineStarts::of(text).line_at(offset), problem)
}

/// The refusal of a pack for a problem in the line `line` of `file`.
pub(crate) fn at_line(file: &str, line: usize, problem: ThemeProblem) -> ThemeError {
    ThemeError::At {
        file: quoted_name(file),
        line,
        problem,
    }
}

/// `name` from a pack as a message shows it.
pub(crate) fn quoted_name(name: &str) -> String {
    quoted(name, MAX_NAME_CHARS)
}
