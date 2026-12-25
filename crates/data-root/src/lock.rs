// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lock that keeps a second program out of a data root (R-NF-23).

use std::fs;
use std::fs::File;
use std::fs::TryLockError;

use spwk_ports_platform::api::FileLocation;

use crate::error::DataRootError;
use crate::error::Problem;
use crate::layout::LOCK_FILE;

/// Whether a process holds the lock of `folder`; creates no lock file.
pub(crate) fn is_held(folder: &FileLocation) -> bool {
    let file = File::options()
        .write(true)
        .open(folder.join(LOCK_FILE).as_path());
    file.is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
}

/// The operating system's lock on a data root, released with the value or the process.
#[derive(Debug)]
pub(crate) struct Lock {
    file: File,
}

impl Lock {
    /// Takes the lock of `folder`, which has to exist, or reports that another program has it.
    pub(crate) fn acquire(folder: &FileLocation) -> Result<Self, DataRootError> {
        let path = folder.join(LOCK_FILE);
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.as_path())
            .map_err(|error| DataRootError::new(folder, error))?;
        match file.try_lock() {
            // A removal deletes the file while it holds the lock; this one is then worth nothing.
            Ok(()) if path.as_path().exists() => Ok(Self { file }),
            Ok(()) | Err(TryLockError::WouldBlock) => {
                Err(DataRootError::new(folder, Problem::InUse))
            }
            Err(TryLockError::Error(error)) => Err(DataRootError::new(folder, error)),
        }
    }

    /// Deletes the lock file and gives the lock up.
    pub(crate) fn remove(self, folder: &FileLocation) -> Result<(), DataRootError> {
        let removed = fs::remove_file(folder.join(LOCK_FILE).as_path());
        drop(self.file);
        removed.map_err(|error| DataRootError::new(folder, error))
    }
}
