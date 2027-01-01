// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Archives that are not read.

use std::io;

use zip::result::ZipError;

/// Why an archive or a file in it was not read.
#[derive(Debug, thiserror::Error)]
pub enum ZipProblem {
    /// The platform cannot read the file.
    #[error(transparent)]
    Io(io::Error),
    /// The file is of another kind, damaged, or uses what no archive for Spurwerk needs.
    #[error("the file is no complete archive that Spurwerk reads")]
    Damaged,
    /// Two files have the same name, so that programs would differ in which one they read.
    #[error("two files in the archive have the same name")]
    SameName,
    /// The archive holds more files than allowed.
    #[error("the archive holds too many files")]
    TooManyFiles,
    /// A file in the archive or its directory is larger than allowed.
    #[error("a file in the archive or its directory is too large")]
    TooLarge,
}

impl From<ZipError> for ZipProblem {
    fn from(error: ZipError) -> Self {
        if let ZipError::Io(error) = error {
            Self::Io(error)
        } else {
            Self::Damaged
        }
    }
}
