// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Collection as the window sees it, and what the window asks of it (ADR-0023).

use std::sync::Arc;

use spwk_collection::api::Collection;
use spwk_collection::api::CollectionCommand;
use spwk_collection::api::CollectionCommandError;
use spwk_collection::api::CollectionEdit;

use crate::project_desk::Changes;
use crate::project_desk::KeptVersion;
use crate::project_desk::SaveProblem;
use crate::project_desk::VersionKey;

/// What the window asks of the Collection.
#[derive(Clone, Debug)]
pub enum CollectionRequest {
    /// Edits it, as one step that can be undone; an import adds its vehicles with this.
    Execute(CollectionCommand),
    /// Undoes the last edit.
    Undo,
    /// Does the last undone edit again.
    Redo,
    /// Writes it over its file.
    Save,
    /// Puts an earlier version in its place, as an edit.
    OpenVersion(VersionKey),
    /// Notes that the unsaved changes of an earlier version are not wanted.
    GiveUp(VersionKey),
    /// Puts the newest version that can be read in the place of a damaged file, or an empty
    /// Collection if there is none.
    Recover,
}

/// The Collection at one moment.
#[derive(Clone, Debug, Default)]
pub struct CollectionState {
    /// The Collection, a new one after every edit.
    pub collection: Arc<Collection>,
    /// What the user can do with it.
    pub access: CollectionAccess,
    /// Whether it differs from its file.
    pub changes: Changes,
    /// The edit that can be undone.
    pub undo: Option<CollectionEdit>,
    /// The edit that can be done again.
    pub redo: Option<CollectionEdit>,
    /// Its earlier versions, the newest first.
    pub versions: Arc<[KeptVersion]>,
    /// The newest changes that the program kept before it ended without saving them.
    pub left_unsaved: Option<KeptVersion>,
}

/// What the user can do with the Collection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollectionAccess {
    /// Change it and save it.
    #[default]
    Editable,
    /// Only look at what could be read, because its file must not be replaced.
    ReadOnly(CollectionFault),
}

/// Why the file of the Collection must not be replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionFault {
    /// The platform cannot read it.
    Unreachable,
    /// It is damaged.
    Damaged,
    /// Another version of the program wrote it.
    OtherVersion,
}

/// Something about the Collection that the user has to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionNotice {
    /// It can only be looked at.
    ReadOnly(CollectionFault),
    /// It was not written.
    NotSaved(SaveProblem),
    /// No version of its unsaved changes is kept.
    NotKept(SaveProblem),
    /// It did not take the last edit.
    Refused(CollectionCommandError),
    /// An earlier version cannot be read.
    VersionNotOpened,
    /// The damaged file is still in its place.
    NotRecovered(SaveProblem),
}
