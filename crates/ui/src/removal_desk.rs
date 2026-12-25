// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window needs from whoever deletes the data of the user.

use std::fmt::Debug;

use spwk_ports_platform::api::FileLocation;

/// Finds and deletes data without making the window wait for the disk.
pub trait RemovalDesk: Debug {
    /// Begins to carry `request` out and returns at once; the window asks one after another.
    fn ask(&mut self, request: RemovalRequest);

    /// What became of the last request, once; `None` while it is not known.
    fn take_answer(&mut self) -> Option<RemovalAnswer>;
}

/// What the window asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemovalRequest {
    /// Looks for the data of other pre-releases.
    FindPreReleases,
    /// Looks for the data of this version and for the data roots that the user chose instead.
    FindAll,
    /// Deletes these folders one after another; each stays as a whole while it is in use.
    Remove(Vec<FileLocation>),
}

/// What became of a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemovalAnswer {
    /// This can be deleted.
    Found {
        /// The folders in the order in which the user reads them.
        folders: Vec<RemovableFolder>,
        /// Whether there may be more, because something could not be read.
        may_miss_some: bool,
    },
    /// What happened to each folder.
    Removed(Vec<RemovedFolder>),
}

/// A folder with data of Spurwerk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovableFolder {
    /// Where it is.
    pub folder: FileLocation,
    /// Whose data it holds.
    pub kind: RemovableKind,
    /// How much its files take up.
    pub bytes: u64,
    /// Why it cannot be deleted now.
    pub obstacle: Option<RemovalObstacle>,
}

/// Whose data a folder holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemovableKind {
    /// The data of the running version, with that of the pre-releases of these names.
    Own(Vec<String>),
    /// The data of the pre-release that the folder is named after.
    PreRelease,
    /// A data root that the user chose at a start.
    Chosen,
}

/// What happened to a folder that the user wanted to delete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovedFolder {
    /// The folder, or the one in it that kept it from being deleted.
    pub folder: FileLocation,
    /// Why it is still there; `None` once it is deleted.
    pub obstacle: Option<RemovalObstacle>,
}

/// Why a folder is not deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalObstacle {
    /// Another program uses it.
    InUse,
    /// It holds something else than data of Spurwerk.
    Foreign,
    /// The disk or the rights of the user do not allow it.
    Disk,
}
