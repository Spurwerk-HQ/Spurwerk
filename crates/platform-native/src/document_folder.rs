// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where the user's own files begin on each platform.

use std::path::PathBuf;

use spwk_ports_platform::api::FileLocation;

/// The folder for the user's documents on Windows and the home folder elsewhere.
#[must_use]
pub fn locate_documents() -> Option<FileLocation> {
    find()
        .filter(|folder| folder.is_absolute())
        .map(FileLocation::new)
}

#[cfg(windows)]
fn find() -> Option<PathBuf> {
    use windows::Storage::UserDataPaths;

    let documents = UserDataPaths::GetDefault().and_then(|paths| paths.Documents());
    Some(PathBuf::from(documents.ok()?.to_os_string()))
}

#[cfg(not(windows))]
fn find() -> Option<PathBuf> {
    std::env::home_dir()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn is_a_folder_that_exists() {
        assert!(locate_documents().unwrap().as_path().is_dir());
    }
}
