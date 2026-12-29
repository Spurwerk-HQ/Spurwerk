// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a pack cannot be used.

use std::io;
use std::str::Utf8Error;

use spwk_ports_platform::api::FileError;
use zip::result::ZipError;

use crate::pack_folder::MAX_PACKS;

/// A pack that cannot be read; the text names no folder of the user's (R-NF-22).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a pack cannot be read: {problem}")]
pub struct PackError {
    /// The name of the folder.
    pub name: String,
    /// What is wrong with it.
    #[source]
    pub problem: PackProblem,
}

/// What is wrong with a pack.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PackProblem {
    /// The pack holds more files than allowed.
    #[error("it has too many files")]
    TooManyFiles,
    /// A file holds something else than text in UTF-8.
    #[error("one of its files is no text in UTF-8")]
    NoText(#[source] Utf8Error),
    /// The folder comes after the largest number of packs.
    #[error("there are more than {MAX_PACKS} packs")]
    TooManyPacks,
    /// Neither the archive nor a single folder in it holds the manifest.
    #[error("the file {0} is missing")]
    NoManifest(&'static str),
    /// The archive cannot be read, is damaged, is encrypted or packed in another way.
    #[error("the archive is damaged or of another kind")]
    NoArchive,
    /// A name in the archive leads out of it, stands twice or does not work on every platform.
    #[error("the archive has a forbidden name")]
    ForbiddenName,
    /// Another installed name differs only in case or is not a pack folder.
    #[error("the name of the pack is already in use")]
    NameConflict,
    /// The destination no longer matches the state shown in the installation report.
    #[error("the destination has changed. Check the pack again")]
    TargetChanged,
    /// A folder exists without a usable version for an explicit replacement.
    #[error("the existing profile cannot be identified. Check its folder before replacing it")]
    UnusableProfile,
    /// A profile must be the only TOML document in its pack.
    #[error("a theme pack must have just one TOML file")]
    ExtraProfile,
    /// A file that should be a font is none, or the program cannot draw with it.
    #[error("{0} is no font that Spurwerk can draw with")]
    NoFont(String),
    /// The manifest names a file that the pack does not have.
    #[error("the file {0}, which the manifest names, is missing")]
    NoFile(String),
    /// The folder or a file cannot be read or written or is too large.
    #[error(transparent)]
    File(#[from] FileError),
}

impl From<io::Error> for PackProblem {
    fn from(error: io::Error) -> Self {
        Self::File(error.into())
    }
}

impl From<ZipError> for PackProblem {
    /// The archive lies in memory, so its content is to blame for every error.
    fn from(_: ZipError) -> Self {
        Self::NoArchive
    }
}
