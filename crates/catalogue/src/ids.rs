// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What articles and data sets are known by (ADR-0054 rule 3).

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

use crate::uuid::Uuid;
use crate::uuid::UuidError;

/// The namespace of the names of other programs.
const IMPORTED: Uuid = Uuid::from_bytes([
    0x01, 0xa2, 0xa6, 0x42, 0x95, 0xed, 0x7f, 0x99, 0xac, 0xa3, 0xb0, 0x7a, 0xaf, 0x0b, 0x2d, 0x01,
]);
/// What stands between the names, none of which holds it.
const SEPARATOR: &str = "\t";

/// The UUID of an article. It never changes and is never given again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArticleId(Uuid);

/// The UUID of a data set of the Catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DataSetId(Uuid);

/// The UUID of a track system. It never changes and is never given again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrackSystemId(Uuid);

impl ArticleId {
    /// The ID with these bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(Uuid::from_bytes(bytes))
    }

    /// The bytes of the ID.
    #[must_use]
    pub const fn bytes(self) -> [u8; 16] {
        self.0.bytes()
    }

    /// An ID of version 4 from `random` bytes.
    #[must_use]
    pub const fn from_random(random: [u8; 16]) -> Self {
        Self(Uuid::from_random(random))
    }

    /// The ID of an article of another program, from the names that tell it apart there: the
    /// program, the maker and the number, or more where the number does not suffice.
    #[must_use]
    pub fn imported(names: &[&str]) -> Self {
        Self(Uuid::named(IMPORTED, &names.join(SEPARATOR)))
    }
}

impl DataSetId {
    /// The ID of what was read from a file of another program, which `version` names.
    #[must_use]
    pub fn imported(tool: &str, version: &str) -> Self {
        Self(Uuid::named(IMPORTED, &[tool, version].join(SEPARATOR)))
    }
}

impl Display for ArticleId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl Display for DataSetId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for ArticleId {
    type Err = UuidError;

    fn from_str(text: &str) -> Result<Self, UuidError> {
        text.parse().map(Self)
    }
}

impl FromStr for DataSetId {
    type Err = UuidError;

    fn from_str(text: &str) -> Result<Self, UuidError> {
        text.parse().map(Self)
    }
}

impl Display for TrackSystemId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for TrackSystemId {
    type Err = UuidError;

    fn from_str(text: &str) -> Result<Self, UuidError> {
        text.parse().map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Project refers to these IDs, so they may never change.
    #[test]
    fn the_names_of_another_program_always_give_the_same_ids() {
        let article = ArticleId::imported(&["Example tool", "Example", "S4"]);
        assert_eq!(article.to_string(), "dd5d9eb0-84fc-57f6-93e7-6bd475517c6e");
        let data_set = DataSetId::imported("Example tool", "00ff");
        assert_eq!(data_set.to_string(), "547d00ea-2e44-5684-b748-7272e20a1cfa");
    }
}
