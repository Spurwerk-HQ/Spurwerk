// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading a backup that anyone could have made.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::fs::File;
use std::io::BufReader;
use std::io::Read;
use std::io::Seek;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use zip::CompressionMethod;
use zip::ZipArchive;

use crate::error::BackupError;
use crate::file_name::is_portable;
use crate::file_name::is_portable_path;
use crate::limits::FILE_LIMIT;
use crate::limits::MANIFEST_LIMIT;
use crate::limits::MAX_FILES;
use crate::limits::TOTAL_LIMIT;
use crate::manifest;
use crate::manifest::Content;
use crate::manifest::MANIFEST;
use crate::manifest::Manifest;
use crate::progress::Progress;

/// A part that this program can restore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnownPart {
    /// The name of the part in the backup.
    pub id: &'static str,
    /// The newest version of its files that the program reads.
    pub schema_version: u32,
}

/// What a backup says about a part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartSummary {
    /// The part.
    pub part: KnownPart,
    /// How many files it has.
    pub files: usize,
}

/// What a backup says about a Project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectSummary {
    /// The name of its file, which is one on every platform and differs from those of the others.
    pub name: String,
    /// The folder that the file came from, to tell the user; never a place to write to.
    pub folder: String,
}

/// An open backup whose files all are as they were saved.
pub struct Backup<R> {
    archive: ZipArchive<R>,
    manifest: Manifest,
    parts: Vec<PartSummary>,
}

impl<R> fmt::Debug for Backup<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut fields = formatter.debug_struct("Backup");
        fields.field("parts", &self.parts).finish_non_exhaustive()
    }
}

/// A backup in a file on the disk.
pub type BackupFile = Backup<BufReader<File>>;

impl BackupFile {
    /// Opens the backup in `file` and checks every file in it. `known` are the parts that the
    /// program can restore; others are passed over.
    ///
    /// # Errors
    ///
    /// Returns [`BackupError`] when the file is no whole backup, breaks a rule or a limit, or comes
    /// from a newer version.
    pub fn open(
        file: &FileLocation,
        known: &[KnownPart],
        progress: &Progress,
    ) -> Result<Self, BackupError> {
        Self::read(BufReader::new(File::open(file.as_path())?), known, progress)
    }
}

impl<R: Read + Seek> Backup<R> {
    /// Reads and checks a backup as [`open`](Backup::open) does.
    ///
    /// # Errors
    ///
    /// Returns the same errors.
    pub fn read(source: R, known: &[KnownPart], progress: &Progress) -> Result<Self, BackupError> {
        let mut archive = ZipArchive::new(source)?;
        // The manifest is one more.
        if archive.len() > MAX_FILES.saturating_add(1) {
            return Err(BackupError::TooLarge);
        }
        let json = read_entry(&mut archive, MANIFEST, MANIFEST_LIMIT);
        let manifest = Manifest::parse(&json.ok_or(BackupError::NoBackup)?)?;
        let parts = check_names(&manifest, known)?;
        let mut backup = Self {
            archive,
            manifest,
            parts,
        };
        backup.check_files(progress)?;
        Ok(backup)
    }

    /// When the backup was made, in whole seconds since the start of 1970, UTC.
    #[must_use]
    pub const fn created(&self) -> u64 {
        self.manifest.created
    }

    /// The version of the program that made the backup.
    #[must_use]
    pub fn application_version(&self) -> &str {
        &self.manifest.application_version
    }

    /// The parts that can be restored.
    #[must_use]
    pub fn parts(&self) -> &[PartSummary] {
        &self.parts
    }

    /// The Projects in the backup.
    #[must_use]
    pub fn projects(&self) -> Vec<ProjectSummary> {
        let projects = self.manifest.projects.iter();
        let projects = projects.map(|project| ProjectSummary {
            name: project.name.clone(),
            folder: project.folder.clone(),
        });
        projects.collect()
    }

    /// Writes the files of the part called `id` into `folder`, which has to be there and empty.
    ///
    /// # Errors
    ///
    /// Returns [`BackupError`] when the backup changed since it was opened, has no such part or the
    /// disk does not take a file. The files before that one stay.
    pub fn unpack_part(
        &mut self,
        files: &dyn FileService,
        id: &str,
        folder: &FileLocation,
        progress: &Progress,
    ) -> Result<(), BackupError> {
        let part = self.manifest.parts.iter().find(|part| part.id == id);
        let part = part.ok_or(BackupError::NoBackup)?;
        for file in &part.files {
            progress.check()?;
            let entry = manifest::part_entry(id, &file.path);
            let content = checked_entry(&mut self.archive, &entry, &file.content);
            let content = content.ok_or_else(|| BackupError::Damaged(vec![entry]))?;
            // Every name was checked when the backup was opened.
            let mut place = folder.clone();
            let mut names = file.path.split('/').peekable();
            while let Some(name) = names.next() {
                place = place.join(name);
                if names.peek().is_some() {
                    fs::create_dir_all(place.as_path())?;
                }
            }
            files.save(&place, &mut |out| out.write_all(&content))?;
            progress.add(file.content.size);
        }
        Ok(())
    }

    /// Begins to count the bytes of these parts and Projects, which are then unpacked.
    pub fn begin(&self, parts: &[&str], projects: &[String], progress: &Progress) {
        let wanted_parts = self.manifest.parts.iter();
        let wanted_parts = wanted_parts.filter(|part| parts.contains(&part.id.as_str()));
        let files = wanted_parts.flat_map(|part| &part.files);
        let wanted_projects = self.manifest.projects.iter();
        let wanted_projects = wanted_projects.filter(|project| projects.contains(&project.name));
        let sizes = files.map(|file| file.content.size);
        let sizes = sizes.chain(wanted_projects.map(|project| project.content.size));
        progress.begin(sizes.sum());
    }
    /// What the Project called `name` holds.
    pub(crate) fn project(&mut self, name: &str) -> Result<Vec<u8>, BackupError> {
        let mut projects = self.manifest.projects.iter();
        let project = projects.find(|project| project.name == name);
        let project = project.ok_or(BackupError::NoBackup)?;
        let entry = manifest::project_entry(name);
        let content = checked_entry(&mut self.archive, &entry, &project.content);
        content.ok_or_else(|| BackupError::Damaged(vec![entry]))
    }
    #[cfg(test)]
    pub(crate) const fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn check_files(&mut self, progress: &Progress) -> Result<(), BackupError> {
        let sizes = entries(&self.manifest).map(|(_, content)| content.size);
        progress.begin(sizes.sum());
        let mut damaged = Vec::new();
        for (entry, content) in entries(&self.manifest) {
            progress.check()?;
            progress.add(content.size);
            if checked_entry(&mut self.archive, &entry, content).is_none() {
                damaged.push(entry);
            }
        }
        if damaged.is_empty() {
            Ok(())
        } else {
            Err(BackupError::Damaged(damaged))
        }
    }
}

/// The name in the archive and the content of every file.
fn entries(manifest: &Manifest) -> impl Iterator<Item = (String, &Content)> {
    let parts = manifest.parts.iter().flat_map(|part| {
        let files = part.files.iter();
        files.map(|file| (manifest::part_entry(&part.id, &file.path), &file.content))
    });
    let projects = manifest.projects.iter();
    let projects = projects.map(|one| (manifest::project_entry(&one.name), &one.content));
    parts.chain(projects)
}

/// Checks names, versions and sizes; returns the parts that are known.
fn check_names(manifest: &Manifest, known: &[KnownPart]) -> Result<Vec<PartSummary>, BackupError> {
    let mut seen = BTreeSet::new();
    let mut total = 0_u64;
    for (entry, content) in entries(manifest) {
        total = total.saturating_add(content.size);
        // On Windows and macOS, `A` and `a` are the same file.
        if !seen.insert(entry.to_lowercase()) {
            return Err(BackupError::NoBackup);
        }
        if content.size > FILE_LIMIT.get() || total > TOTAL_LIMIT || seen.len() > MAX_FILES {
            return Err(BackupError::TooLarge);
        }
    }
    let projects = &manifest.projects;
    let mut parts = Vec::new();
    let mut ids = BTreeSet::new();
    for part in &manifest.parts {
        let has_names = part.files.iter().all(|file| is_portable_path(&file.path));
        if !is_portable(&part.id) || !has_names || !ids.insert(&part.id) {
            return Err(BackupError::NoBackup);
        }
        let Some(known) = known.iter().find(|known| known.id == part.id) else {
            continue;
        };
        if part.schema_version > known.schema_version {
            return Err(BackupError::Newer);
        }
        parts.push(PartSummary {
            part: *known,
            files: part.files.len(),
        });
    }
    if projects.iter().all(|project| is_portable(&project.name)) {
        Ok(parts)
    } else {
        Err(BackupError::NoBackup)
    }
}

/// What the entry `name` holds if that is what the manifest says.
fn checked_entry(
    archive: &mut ZipArchive<impl Read + Seek>,
    name: &str,
    expected: &Content,
) -> Option<Vec<u8>> {
    let content = read_entry(archive, name, expected.size)?;
    (Content::of(&content) == *expected).then_some(content)
}

/// What the entry `name` holds if that is no larger than `limit`, whatever the archive says.
fn read_entry(
    archive: &mut ZipArchive<impl Read + Seek>,
    name: &str,
    limit: u64,
) -> Option<Vec<u8>> {
    let entry = archive.by_name(name).ok()?;
    let method = entry.compression();
    let is_readable = matches!(
        method,
        CompressionMethod::Stored | CompressionMethod::Deflated
    );
    if entry.encrypted() || !is_readable {
        return None;
    }
    let mut content = Vec::new();
    let mut entry = entry.take(limit.saturating_add(1));
    entry.read_to_end(&mut content).ok()?;
    (content.len() as u64 <= limit).then_some(content)
}

#[cfg(test)]
mod tests;
