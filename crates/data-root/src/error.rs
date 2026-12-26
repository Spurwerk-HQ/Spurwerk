// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a data root cannot be used.

use std::io;

use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;

/// A folder that cannot be used as the data root.
///
/// The text names no path (R-NF-22); whoever tells the user adds `folder`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the data root cannot be used: {problem}")]
pub struct DataRootError {
    /// The folder that has the problem.
    pub folder: FileLocation,
    /// What is wrong with it.
    #[source]
    pub problem: Problem,
}

impl DataRootError {
    pub(crate) fn new(folder: &FileLocation, problem: impl Into<Problem>) -> Self {
        Self {
            folder: folder.clone(),
            problem: problem.into(),
        }
    }
}

/// What is wrong with a data root.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Problem {
    /// The folder holds something else than the data of Spurwerk, or is no folder.
    #[error("it is neither empty nor a data root")]
    Foreign,
    /// Another process holds the lock.
    #[error("another program uses it")]
    InUse,
    /// A newer version of Spurwerk wrote the layout.
    #[error("a newer version wrote it")]
    Newer,
    /// A file of the layout cannot be understood.
    #[error("one of its files is damaged")]
    Damaged,
    /// An exchange of sections can neither go on nor be taken back; the next start tries again.
    #[error("an exchange of its data is not finished")]
    Unfinished,
    /// A file or folder cannot be created, read, written or deleted.
    #[error(transparent)]
    File(#[from] FileError),
}

impl From<io::Error> for Problem {
    fn from(error: io::Error) -> Self {
        Self::File(error.into())
    }
}
