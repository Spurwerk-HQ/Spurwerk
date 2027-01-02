// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a check of the repository's files found.

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

/// One violation at a place in the repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    /// Path relative to the repository root, with `/` as separator.
    pub(crate) file: String,
    /// Line number, starting at 1.
    pub(crate) line: usize,
    pub(crate) message: String,
}

impl Display for Finding {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}: {}", self.file, self.line, self.message)
    }
}
