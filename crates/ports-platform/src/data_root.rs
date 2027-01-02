// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where the program keeps everything it writes for a user (04 §8.1).

use crate::file::FileLocation;

/// The folder chosen for the user's data, before anything looked into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataRootPlace {
    /// The data root to use.
    pub folder: FileLocation,
    /// The data root of the installation, when the user chose another one and it is known.
    pub replaced: Option<FileLocation>,
}

/// Why the platform names no folder for the user's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum LocateError {
    /// The path the user gave is empty or cannot be completed.
    #[error("the given path names no folder")]
    InvalidPath,
    /// The platform does not say where the user's data belongs.
    #[error("the platform names no folder for user data")]
    NoDefault,
}
