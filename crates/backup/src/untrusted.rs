// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every file that is opened as a backup has to survive.

use std::io::Cursor;

use crate::error::BackupError;
use crate::file_name::is_project_name;
use crate::progress::Progress;
use crate::reader::Backup;
use crate::reader::KnownPart;

const KNOWN: [KnownPart; 2] = [
    KnownPart {
        id: "settings",
        schema_version: 1,
    },
    KnownPart {
        id: "themes",
        schema_version: 1,
    },
];

/// Whether `file` is refused, or is a backup that names only files of its own.
#[must_use]
pub fn is_safe(file: &[u8]) -> bool {
    match Backup::read(Cursor::new(file), &KNOWN, &Progress::default()) {
        Ok(backup) => {
            let projects = backup.projects();
            projects
                .iter()
                .all(|project| is_project_name(&project.name))
        }
        Err(BackupError::Damaged(names)) => !names.is_empty(),
        Err(_) => true,
    }
}
