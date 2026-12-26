// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The pieces of an imported layout by what the file calls them.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_track::api::ImportedAs;

use crate::matcher::Recognition;

/// The pieces of an imported layout that the file calls the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceGroup {
    /// What the file calls them.
    pub label: Option<Arc<ImportedAs>>,
    /// The article that they probably are.
    pub suggestion: Option<Arc<ImportedAs>>,
    /// What the Catalogue knows of them.
    pub recognition: Recognition,
    /// Whether the file does not tell the ways, which were derived from the ends.
    pub is_derived: bool,
    /// How many there are.
    pub count: usize,
}

/// What the pieces of a group have in common: the label, the suggestion, what the Catalogue knows
/// and whether their ways are derived.
pub(crate) type GroupKey = (
    Option<Arc<ImportedAs>>,
    Option<Arc<ImportedAs>>,
    Recognition,
    bool,
);

/// The groups, those that are not recognised first.
pub(crate) fn grouped(groups: BTreeMap<GroupKey, usize>) -> Vec<PieceGroup> {
    let groups = groups.into_iter();
    let groups = groups.map(
        |((label, suggestion, recognition, is_derived), count)| PieceGroup {
            label,
            suggestion,
            recognition,
            is_derived,
            count,
        },
    );
    let mut groups: Vec<_> = groups.collect();
    groups.sort_by_key(|group| match group.recognition {
        Recognition::OtherShape => 0,
        Recognition::Unknown => 1,
        Recognition::Nameless => 2,
        Recognition::Article(_) => 3,
    });
    groups
}
