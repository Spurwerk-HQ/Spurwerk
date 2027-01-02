// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The manifest of a backup.

use serde::Deserialize;
use serde::Serialize;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::is_plain_line;

use crate::error::BackupError;

pub(crate) const FORMAT: &str = "org.spurwerk.backup";
pub(crate) const SCHEMA_VERSION: u32 = 1;
/// The name of the manifest in the archive.
pub(crate) const MANIFEST: &str = "manifest.json";

/// The longest version of a program and the longest folder in characters.
const MAX_VERSION_CHARS: usize = 64;
const MAX_FOLDER_CHARS: usize = 4096;

/// What tells the kind and version of a backup.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Head {
    format: String,
    schema_version: u32,
}

/// What a backup holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Manifest {
    /// Always `org.spurwerk.backup`.
    pub(crate) format: String,
    /// The version of the backup's format, 1.
    pub(crate) schema_version: u32,
    /// The version of the program that wrote the backup.
    pub(crate) application_version: String,
    /// When the backup was made, in whole seconds since 1970-01-01T00:00:00Z.
    pub(crate) created: u64,
    /// The parts of the data root.
    pub(crate) parts: Vec<Part>,
    /// The files of Projects.
    pub(crate) projects: Vec<Project>,
}

/// The files of one store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Part {
    /// The name of the part, such as `settings`, which is also the name of its folder in `parts/`.
    pub(crate) id: String,
    /// The version of what the files hold.
    pub(crate) schema_version: u32,
    pub(crate) files: Vec<File>,
}

/// A file of a part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct File {
    /// The path below the folder of the part, with `/` between folders.
    pub(crate) path: String,
    pub(crate) content: Content,
}

/// The file of a Project, which lies in `projects/` under its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct Project {
    /// The name of the file, different from those of the other Projects.
    pub(crate) name: String,
    /// The folder that the file came from, to tell people, or nothing if it cannot be shown in one
    /// line; never a place to write to.
    pub(crate) folder: String,
    pub(crate) content: Content,
}

/// What an entry of the archive has to hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct Content {
    /// The size in bytes.
    pub(crate) size: u64,
    /// The SHA-256 as 64 lower-case hexadecimal digits.
    pub(crate) sha256: String,
}

impl Content {
    pub(crate) fn of(content: &[u8]) -> Self {
        Self {
            size: content.len() as u64,
            sha256: ContentHash::of(content).to_string(),
        }
    }
}

impl Manifest {
    /// Reads a manifest that anyone may have written; its names are not checked yet.
    pub(crate) fn parse(json: &[u8]) -> Result<Self, BackupError> {
        let head: Head = serde_json::from_slice(json).or(Err(BackupError::NoBackup))?;
        if head.format != FORMAT || head.schema_version == 0 {
            return Err(BackupError::NoBackup);
        }
        if head.schema_version > SCHEMA_VERSION {
            return Err(BackupError::Newer);
        }
        serde_json::from_slice(json).or(Err(BackupError::NoBackup))
    }

    /// Whether the texts for people can be shown as they are.
    pub(crate) fn has_plain_texts(&self) -> bool {
        let mut projects = self.projects.iter();
        is_plain_line(&self.application_version, MAX_VERSION_CHARS)
            && projects.all(|project| is_plain_folder(&project.folder))
    }
}

/// Whether the folder of a Project can be shown as it is.
pub(crate) fn is_plain_folder(folder: &str) -> bool {
    is_plain_line(folder, MAX_FOLDER_CHARS)
}

/// The name of a part's file in the archive.
pub(crate) fn part_entry(part: &str, path: &str) -> String {
    format!("parts/{part}/{path}")
}

/// The name of a Project in the archive.
pub(crate) fn project_entry(name: &str) -> String {
    format!("projects/{name}")
}
