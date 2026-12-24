// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window learns about imports into the Catalogue (R-IO-17).

use std::sync::Arc;

use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::ThirdPartySource;
use spwk_ports_interchange::api::SkippedEntry;

/// What an import would bring, before it changes anything.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportPreview {
    /// The articles with the file that they come from.
    pub set: Arc<ImportedSet>,
    /// The entries that are left out.
    pub skipped: Vec<SkippedEntry>,
    /// The number of entries that are no track.
    pub other_entries: usize,
    /// What the Catalogue has of the same collection.
    pub known: KnownImport,
}

/// What the Catalogue has of a collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownImport {
    /// Nothing.
    None,
    /// Another version of it.
    OtherVersion,
    /// The same version.
    SameVersion,
}

/// How many files of the Catalogue cannot be used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnreadSets {
    /// Files with the user's imports.
    pub imported: usize,
    /// Files that come with the program.
    pub shipped: usize,
}

/// Third-party data that pieces of the Project need and the Catalogue does not have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingCollection {
    /// The data.
    pub source: ThirdPartySource,
    /// What the Catalogue has of it instead.
    pub known: KnownImport,
}

/// Why a file cannot be imported.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportFailure {
    /// There is no such file.
    Missing,
    /// The file is protected.
    Denied,
    /// The file is of another kind.
    OtherKind,
    /// The importer does not read this version of the format.
    OtherVersion(String),
    /// The content contradicts itself.
    Damaged,
    /// The file is too large.
    TooLarge,
    /// The platform cannot read the file.
    Unreadable,
}
