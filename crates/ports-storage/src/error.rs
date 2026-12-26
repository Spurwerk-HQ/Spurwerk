// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Files that cannot be read and scopes that cannot be written.

/// Why a file is not opened. No text names a path or anything the file holds except the version of
/// a program.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ReadError {
    /// The file is of another kind or cut off.
    #[error("the file is of another kind or incomplete")]
    NotThisKind,
    /// The file breaks a rule of its format that every program that writes it keeps.
    #[error("the file breaks a rule of its format: {0}")]
    Refused(&'static str),
    /// The file is larger than the format allows.
    #[error("the file is larger than its format allows")]
    TooLarge,
    /// A pre-release wrote the file, which only the same pre-release opens (O-70).
    #[error("the pre-release {0} wrote the file")]
    OtherPreRelease(String),
    /// A newer program wrote the file in a way that this one cannot read at all.
    #[error("a newer version wrote the file")]
    Newer,
}

/// Why nothing is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum WriteError {
    /// The file would be larger than its own reader allows.
    #[error("the file would be larger than its format allows")]
    TooLarge,
    /// A value cannot be written.
    #[error("a value cannot be written")]
    Unwritable,
}
