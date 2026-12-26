// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What came out of a file.

/// The name of a part of a file, as its format defines it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PartName(&'static str);

impl PartName {
    /// The part that the format calls `name`.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// The name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// Why a part is missing from what was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartProblem {
    /// The part is damaged.
    Damaged,
    /// A newer version of the program wrote it.
    Newer,
    /// An earlier version of the program wrote it, and it cannot be carried over to this one.
    NotMigrated,
}

/// A part that could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartReport {
    /// The part.
    pub part: PartName,
    /// Why it is missing.
    pub problem: PartProblem,
}

/// Whether what was read may be saved over its file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Access {
    /// Everything was read.
    Editable,
    /// Saving would lose what these parts hold, or what a newer version knows of the file.
    ReadOnly(Vec<PartReport>),
}

/// A scope as its file holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened<T> {
    /// The scope, without the parts that could not be read.
    pub scope: T,
    /// Whether it may be saved over its file.
    pub access: Access,
}
