// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing a backup.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;

use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::StoredPart;
use zip::CompressionMethod;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;
use zip::write::StreamWriter;

use crate::error::BackupError;
use crate::file_name;
use crate::file_name::is_project_name;
use crate::limits::FILE_LIMIT;
use crate::limits::MANIFEST_LIMIT;
use crate::limits::MAX_FILES;
use crate::limits::TOTAL_LIMIT;
use crate::manifest;
use crate::manifest::Content;
use crate::manifest::FORMAT;
use crate::manifest::MANIFEST;
use crate::manifest::Manifest;
use crate::manifest::SCHEMA_VERSION;
use crate::part_files::PartFiles;
use crate::progress::Progress;

/// What goes into a backup.
#[derive(Clone, Copy, Debug)]
pub struct BackupPlan<'a> {
    /// The parts of the data root.
    pub parts: &'a [StoredPart],
    /// The files of Projects.
    pub projects: &'a [FileLocation],
    /// The version of the program.
    pub application_version: &'a str,
    /// The present time in whole seconds since the start of 1970, UTC.
    pub created: u64,
    /// Follows the work and can end it.
    pub progress: &'a Progress,
}

/// Saves a backup under `target`, which holds the whole backup afterwards or what it held before.
///
/// Returns the names of the files that were left out, because another platform could not take them.
///
/// # Errors
///
/// Returns [`BackupError`] when a file cannot be read, the target cannot be written or a limit is
/// exceeded.
pub fn write(
    files: &dyn FileService,
    target: &FileLocation,
    plan: &BackupPlan<'_>,
) -> Result<Vec<String>, BackupError> {
    let mut left_out = Vec::new();
    let mut failure = None;
    let saved = files.save(target, &mut |out| {
        write_archive(files, out, plan).map_or_else(
            |error| {
                failure = Some(error);
                Err(io::Error::other("the backup is incomplete"))
            },
            |names| {
                left_out = names;
                Ok(())
            },
        )
    });
    match (saved, failure) {
        (Ok(()), _) => Ok(left_out),
        (Err(_), Some(failure)) => Err(failure),
        (Err(error), None) => Err(error.into()),
    }
}

/// Writes the archive and counts what it holds.
struct Archive<'a> {
    files: &'a dyn FileService,
    out: ZipWriter<StreamWriter<&'a mut dyn Write>>,
    progress: &'a Progress,
    count: usize,
    total: u64,
}

impl Archive<'_> {
    /// Copies the file at `place` into the entry `name`.
    fn add(
        &mut self,
        name: &str,
        place: &FileLocation,
        method: CompressionMethod,
    ) -> Result<Content, BackupError> {
        self.progress.check()?;
        let content = self.files.read(place, FILE_LIMIT);
        let content = content.map_err(|error| {
            if error == FileError::TooLarge {
                BackupError::TooLarge
            } else {
                error.into()
            }
        })?;
        self.count = self.count.saturating_add(1);
        self.total = self.total.saturating_add(content.len() as u64);
        if self.count > MAX_FILES || self.total > TOTAL_LIMIT {
            return Err(BackupError::TooLarge);
        }
        self.write(name, &content, method)?;
        self.progress.add(content.len() as u64);
        Ok(Content::of(&content))
    }

    fn write(
        &mut self,
        name: &str,
        content: &[u8],
        method: CompressionMethod,
    ) -> Result<(), BackupError> {
        let options = SimpleFileOptions::default().compression_method(method);
        self.out.start_file(name, options)?;
        Ok(self.out.write_all(content)?)
    }
}

/// The name of each Project in the backup, and the names of files that cannot be in one.
fn name_projects(places: &[FileLocation]) -> (Vec<(String, &FileLocation)>, Vec<String>) {
    let mut taken = BTreeSet::new();
    let mut named = Vec::with_capacity(places.len());
    let mut left_out = Vec::new();
    for place in places {
        let name = file_name::free(&place.name(), |name| taken.contains(&name.to_lowercase()));
        if is_project_name(&name) {
            taken.insert(name.to_lowercase());
            named.push((name, place));
        } else {
            left_out.push(name);
        }
    }
    (named, left_out)
}

fn write_archive(
    files: &dyn FileService,
    out: &mut dyn Write,
    plan: &BackupPlan<'_>,
) -> Result<Vec<String>, BackupError> {
    let mut left_out = Vec::new();
    let found = plan.parts.iter().map(|part| PartFiles::find(&part.folder));
    let found = found.collect::<Result<Vec<_>, _>>()?;
    let places = found.iter().flat_map(|part| &part.files);
    let (named, nameless) = name_projects(plan.projects);
    let places = places.map(|(_, place)| place);
    let places = places.chain(named.iter().map(|(_, place)| *place));
    // A file that cannot be asked for its size fails when it is read.
    let sizes = places.map(|place| fs::metadata(place.as_path()).map_or(0, |data| data.len()));
    plan.progress.begin(sizes.sum());
    let mut archive = Archive {
        files,
        out: ZipWriter::new_stream(out),
        progress: plan.progress,
        count: 0,
        total: 0,
    };
    let mut parts = Vec::with_capacity(plan.parts.len());
    for (part, found) in plan.parts.iter().zip(found) {
        left_out.extend(found.left_out);
        let mut files = Vec::with_capacity(found.files.len());
        for (path, place) in found.files {
            let entry = manifest::part_entry(part.id, &path);
            let content = archive.add(&entry, &place, CompressionMethod::Deflated)?;
            files.push(manifest::File { path, content });
        }
        parts.push(manifest::Part {
            id: part.id.to_owned(),
            schema_version: part.schema_version,
            files,
        });
    }
    left_out.extend(nameless);
    let mut projects = Vec::with_capacity(named.len());
    for (name, place) in named {
        // The file of a Project is a compressed archive itself.
        let entry = manifest::project_entry(&name);
        let content = archive.add(&entry, place, CompressionMethod::Stored)?;
        let folder = place.as_path().parent().map(Path::to_string_lossy);
        let folder = folder.filter(|folder| manifest::is_plain_folder(folder));
        projects.push(manifest::Project {
            name,
            folder: folder.unwrap_or_default().into_owned(),
            content,
        });
    }
    let manifest = Manifest {
        format: FORMAT.to_owned(),
        schema_version: SCHEMA_VERSION,
        application_version: plan.application_version.to_owned(),
        created: plan.created,
        parts,
        projects,
    };
    let json = serde_json::to_vec_pretty(&manifest).or(Err(BackupError::TooLarge))?;
    if json.len() as u64 > MANIFEST_LIMIT {
        return Err(BackupError::TooLarge);
    }
    archive.write(MANIFEST, &json, CompressionMethod::Deflated)?;
    archive.out.finish()?;
    Ok(left_out)
}

#[cfg(test)]
mod tests;
