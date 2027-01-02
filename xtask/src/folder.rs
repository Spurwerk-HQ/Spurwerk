// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files below a folder.

use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

/// A folder could not be listed.
#[derive(Debug, thiserror::Error)]
#[error("{path} could not be read: {source}")]
pub(crate) struct FolderError {
    path: PathBuf,
    source: io::Error,
}

/// Every file below `folder` by its path in it, with `/` between folders, in a fixed order.
pub(crate) fn files(folder: &Path) -> Result<Vec<(String, PathBuf)>, FolderError> {
    let mut files = Vec::new();
    let mut folders = vec![(String::new(), folder.to_path_buf())];
    while let Some((prefix, folder)) = folders.pop() {
        for path in entries(&folder)? {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if path.is_dir() {
                folders.push((format!("{prefix}{name}/"), path));
            } else {
                files.push((format!("{prefix}{name}"), path));
            }
        }
    }
    files.sort();
    Ok(files)
}

/// The files and folders directly in `folder`.
pub(crate) fn entries(folder: &Path) -> Result<Vec<PathBuf>, FolderError> {
    let at = |source| FolderError {
        path: folder.to_path_buf(),
        source,
    };
    let entries = fs::read_dir(folder).map_err(at)?;
    let paths = entries.map(|entry| entry.map(|entry| entry.path()));
    paths.collect::<Result<_, _>>().map_err(at)
}
