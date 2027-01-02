// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading files and saving them without ever damaging the old content.

use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::io;
use std::io::ErrorKind;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

/// Where a file or folder is.
///
/// Its `Debug` form hides the path, so that no log gets it by accident (R-NF-22).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileLocation(PathBuf);

impl FileLocation {
    /// The place that `path` names.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    /// The path, for the platform and for showing it to the user, never for a log.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }

    /// The name of the file or folder as the user reads it.
    #[must_use]
    pub fn name(&self) -> String {
        let name = self.0.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    /// The place `name` inside this folder.
    #[must_use]
    pub fn join(&self, name: &str) -> Self {
        Self(self.0.join(name))
    }
}

impl Debug for FileLocation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FileLocation")
            .finish_non_exhaustive()
    }
}

/// The largest number of bytes that a read may bring into memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ByteLimit(u64);

impl ByteLimit {
    /// A limit of `bytes`.
    #[must_use]
    pub const fn new(bytes: u64) -> Self {
        Self(bytes)
    }

    /// The limit in bytes.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Why a file could not be read or saved; it names no path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FileError {
    /// There is no such file, or no such folder to save it in.
    #[error("the file or its folder does not exist")]
    NotFound,
    /// The file or its folder is protected.
    #[error("access to the file was denied")]
    Denied,
    /// The disk or the quota is full.
    #[error("there is no space left for the file")]
    NoSpace,
    /// The file is larger than the caller's limit.
    #[error("the file is larger than allowed")]
    TooLarge,
    /// The platform reports another problem.
    #[error("the platform reports a problem with the file: {0}")]
    Platform(ErrorKind),
}

impl From<io::Error> for FileError {
    fn from(error: io::Error) -> Self {
        let kind = error.kind();
        if kind == ErrorKind::NotFound {
            Self::NotFound
        } else if kind == ErrorKind::PermissionDenied || kind == ErrorKind::ReadOnlyFilesystem {
            Self::Denied
        } else if kind == ErrorKind::StorageFull || kind == ErrorKind::QuotaExceeded {
            Self::NoSpace
        } else {
            Self::Platform(kind)
        }
    }
}

/// Writes the whole content of a file, or fails and thereby cancels the save.
pub type WriteContent<'a> = dyn FnMut(&mut dyn Write) -> io::Result<()> + 'a;

/// What there is at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A file.
    File,
    /// A folder.
    Folder,
    /// Nothing, in a folder that exists.
    Free,
}

/// Reads files and saves them atomically. Every call blocks until the disk is done.
pub trait FileService: Send + Sync {
    /// Reads the whole file if it is no larger than `limit`.
    ///
    /// # Errors
    ///
    /// Returns [`FileError`] when the file is missing, protected, too large or unreadable.
    fn read(&self, file: &FileLocation, limit: ByteLimit) -> Result<Vec<u8>, FileError>;

    /// Saves what `write` produces under `file`, which afterwards holds either the whole new content
    /// or, after any failure or a crash, exactly what it held before.
    ///
    /// # Errors
    ///
    /// Returns [`FileError`] when `write` fails, the folder is missing, the old file is protected or
    /// the platform cannot write.
    fn save(&self, file: &FileLocation, write: &mut WriteContent<'_>) -> Result<(), FileError>;

    /// Whether both places name one existing file, also through a link or another spelling.
    fn is_same_file(&self, one: &FileLocation, other: &FileLocation) -> bool;

    /// What there is at `place`.
    ///
    /// # Errors
    ///
    /// Returns [`FileError`] when the folder of the place is missing or cannot be read.
    fn find(&self, place: &FileLocation) -> Result<Place, FileError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neither_a_location_nor_an_error_shows_a_path() {
        let location = FileLocation::new(PathBuf::from("/home/someone/Project.spwk"));
        assert!(!format!("{location:?}").contains("someone"));
        let error = io::Error::new(ErrorKind::ResourceBusy, "/home/someone is busy");
        let error = FileError::from(error);
        assert!(!format!("{error} {error:?}").contains("someone"));
    }
}
