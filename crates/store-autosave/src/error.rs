// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a version was not kept or found.

use std::io;

use spwk_ports_platform::api::FileError;
use spwk_ports_storage::api::WriteError;

/// Why a version was not kept or found; the text names no path (R-NF-22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AutosaveError {
    /// The folder of the versions or a file in it cannot be read or written.
    #[error(transparent)]
    File(#[from] FileError),
    /// What belongs to the ring cannot be written.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// There is no such ring.
    #[error("there are no versions of this Project")]
    Unknown,
}

impl From<io::Error> for AutosaveError {
    fn from(error: io::Error) -> Self {
        Self::File(error.into())
    }
}
