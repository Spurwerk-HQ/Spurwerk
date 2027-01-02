// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Backups that cannot be written or read.

use std::io;

use spwk_ports_platform::api::FileError;
use spwk_zip_reader::api::ZipProblem;
use zip::result::ZipError;

/// Why a backup was not written or not opened. No text names a path of the user's computer.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BackupError {
    /// The platform cannot read or write a file.
    #[error(transparent)]
    File(#[from] FileError),
    /// The file is of another kind or cut off.
    #[error("the file is no complete backup")]
    NoBackup,
    /// A newer version of the program wrote the backup or a part of it.
    #[error("a newer version of the program wrote the backup")]
    Newer,
    /// These files in the backup are missing or differ from what was saved.
    #[error("these files in the backup are damaged: {}", .0.join(", "))]
    Damaged(Vec<String>),
    /// The user ended the work.
    #[error("the backup was cancelled")]
    Cancelled,
    /// There is more to save than a backup holds.
    #[error("the files are too large or too many for a backup")]
    TooLarge,
}

impl From<io::Error> for BackupError {
    fn from(error: io::Error) -> Self {
        Self::File(error.into())
    }
}

impl From<ZipError> for BackupError {
    fn from(error: ZipError) -> Self {
        if let ZipError::Io(error) = error {
            error.into()
        } else {
            Self::NoBackup
        }
    }
}

impl From<ZipProblem> for BackupError {
    fn from(problem: ZipProblem) -> Self {
        match problem {
            ZipProblem::Io(error) => error.into(),
            ZipProblem::TooManyFiles | ZipProblem::TooLarge => Self::TooLarge,
            ZipProblem::Damaged | ZipProblem::SameName => Self::NoBackup,
        }
    }
}
