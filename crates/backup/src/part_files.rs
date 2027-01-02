// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files of a part in the data root.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;

use spwk_ports_platform::api::FileLocation;

use crate::error::BackupError;
use crate::file_name::is_part_path;
use crate::limits::MAX_DEPTH;
use crate::limits::MAX_FILES;

/// The files that a part has now, in the order of their paths.
#[derive(Debug, Default)]
pub(crate) struct PartFiles {
    /// The path below the folder, with `/` between folders, and the place on the disk.
    pub(crate) files: Vec<(String, FileLocation)>,
    /// The paths of what no other platform could take or what does not show its name as it is.
    pub(crate) left_out: Vec<String>,
}

impl PartFiles {
    /// Lists the files below `folder`; a missing folder has none.
    pub(crate) fn find(folder: &FileLocation) -> Result<Self, BackupError> {
        let mut found = Self::default();
        found.add(folder, "", MAX_DEPTH)?;
        found
            .files
            .sort_unstable_by(|one, other| one.0.cmp(&other.0));
        // On Windows and macOS, `A` and `a` are the same file.
        let mut seen = BTreeSet::new();
        let left_out = &mut found.left_out;
        found.files.retain(|(path, _)| {
            let is_new = seen.insert(path.to_lowercase());
            if !is_new {
                left_out.push(path.clone());
            }
            is_new
        });
        Ok(found)
    }

    fn add(&mut self, folder: &FileLocation, path: &str, depth: usize) -> Result<(), BackupError> {
        let entries = match fs::read_dir(folder.as_path()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.into()),
        };
        for entry in entries {
            let entry = entry?;
            let place = FileLocation::new(entry.path());
            let path = format!("{path}{}", place.name());
            // A link counts as neither, so nothing outside the data root gets in.
            let kind = entry.file_type()?;
            let is_usable = is_part_path(&path) && entry.file_name().to_str().is_some();
            if is_usable && kind.is_file() {
                self.files.push((path, place));
                if self.files.len() > MAX_FILES {
                    return Err(BackupError::TooLarge);
                }
            } else if is_usable && kind.is_dir() && depth > 0 {
                self.add(&place, &format!("{path}/"), depth - 1)?;
            } else {
                self.left_out.push(path);
            }
        }
        Ok(())
    }
}
