// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The names inside a data root and how to recognise one.

use std::fs;
use std::io::ErrorKind;

use serde::Deserialize;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::error::DataRootError;
use crate::error::Problem;
use crate::program_version::ProgramVersion;
use crate::toml_file;

/// The version of the layout that this program writes.
const SCHEMA: u32 = 1;
pub(crate) const VERSION_FILE: &str = "data-root.toml";
/// How the temporary files begin that a save of the version file can leave after a crash.
const VERSION_FILE_REMAINS: &str = "data-root.toml.";
const VERSION_FILE_LIMIT: ByteLimit = ByteLimit::new(4096);

pub(crate) const LOCK_FILE: &str = "data-root.lock";
pub(crate) const PRE_RELEASES: &str = "pre-releases";

/// The part of a data root that belongs to one kind of data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Section {
    /// What the user set in the program.
    Settings,
    /// The local logs.
    Logs,
    /// The language packs of the user, each in a folder of its own.
    Languages,
    /// The themes of the user, each in a folder of its own.
    Themes,
    /// The versions of Projects that autosave keeps.
    Autosave,
    /// The data sets that the user added to the Catalogue.
    Catalogue,
    /// The prices of the user.
    Prices,
    /// What the user owns.
    Collection,
    /// The versions of the Collection that autosave keeps.
    CollectionVersions,
}

impl Section {
    /// The name of the part, which never changes and is also that of its folder.
    #[must_use]
    pub const fn folder_name(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::Logs => "logs",
            Self::Languages => "languages",
            Self::Themes => "themes",
            Self::Autosave => "autosave",
            Self::Catalogue => "catalogue",
            Self::Prices => "prices",
            Self::Collection => "collection",
            Self::CollectionVersions => "autosave/collection",
        }
    }
}

/// What a folder is before the program writes into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Content {
    /// The folder does not exist.
    Missing,
    /// The folder holds nothing of the user's.
    Empty,
    /// The folder has a version file or holds nothing but data roots of pre-releases.
    DataRoot,
    /// The folder holds something else, or there is a file in its place.
    Foreign,
}

/// Which folders count as a part of a data root.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    /// The data root itself, which can hold those of pre-releases.
    Root,
    /// The data root of a pre-release.
    PreRelease,
}

/// Finds out what `root` is, without changing it.
pub(crate) fn inspect(root: &FileLocation) -> Result<Content, DataRootError> {
    inspect_level(root, Level::Root)
}

/// Finds out what `folder` is, which lies where a pre-release has its data; a link is foreign.
pub(crate) fn inspect_pre_release(folder: &FileLocation) -> Result<Content, DataRootError> {
    if folder.as_path().is_symlink() {
        return Ok(Content::Foreign);
    }
    inspect_level(folder, Level::PreRelease)
}

fn inspect_level(folder: &FileLocation, level: Level) -> Result<Content, DataRootError> {
    let fail = |error: std::io::Error| DataRootError::new(folder, error);
    match fs::metadata(folder.as_path()) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => return Ok(Content::Foreign),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Content::Missing),
        Err(error) => return Err(fail(error)),
    }
    if has_version_file(folder) {
        return Ok(Content::DataRoot);
    }
    let mut content = Content::Empty;
    for entry in fs::read_dir(folder.as_path()).map_err(fail)? {
        let name = entry.map_err(fail)?.file_name();
        let name = name.to_string_lossy();
        if name == LOCK_FILE || name.starts_with(VERSION_FILE_REMAINS) {
            continue;
        }
        if name != PRE_RELEASES || level == Level::PreRelease {
            return Ok(Content::Foreign);
        }
        for pre_release in pre_releases(folder)? {
            match inspect_level(&pre_release, Level::PreRelease)? {
                Content::Foreign => return Ok(Content::Foreign),
                Content::DataRoot => content = Content::DataRoot,
                Content::Missing | Content::Empty => {}
            }
        }
    }
    Ok(content)
}

/// The folders of all pre-releases below `root`.
pub(crate) fn pre_releases(root: &FileLocation) -> Result<Vec<FileLocation>, DataRootError> {
    let folder = root.join(PRE_RELEASES);
    let fail = |error: std::io::Error| DataRootError::new(&folder, error);
    let entries = match fs::read_dir(folder.as_path()) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(fail(error)),
    };
    let entries = entries.map(|entry| Ok(FileLocation::new(entry.map_err(fail)?.path())));
    entries.collect()
}

/// The folder below `root` that belongs to `version`: the root itself from 1.0.0 on.
pub(crate) fn folder_of(root: &FileLocation, version: ProgramVersion) -> FileLocation {
    if version.is_before_first_release() {
        root.join(PRE_RELEASES).join(version.as_str())
    } else {
        root.clone()
    }
}

/// What every version of the layout says about itself.
#[derive(Deserialize)]
struct VersionFile {
    schema: u32,
}

/// Whether `folder` has been marked as a data root.
pub(crate) fn has_version_file(folder: &FileLocation) -> bool {
    folder.join(VERSION_FILE).as_path().is_file()
}

/// Checks that this program understands the layout of `folder`.
pub(crate) fn check_schema(
    files: &dyn FileService,
    folder: &FileLocation,
) -> Result<(), DataRootError> {
    let fail = |problem| DataRootError::new(folder, problem);
    let content = files
        .read(&folder.join(VERSION_FILE), VERSION_FILE_LIMIT)
        .map_err(|error| fail(error.into()))?;
    check_version(&content).map_err(fail)
}

fn check_version(content: &[u8]) -> Result<(), Problem> {
    let file: VersionFile = toml_file::parse(content)?;
    if file.schema > SCHEMA {
        Err(Problem::Newer)
    } else {
        Ok(())
    }
}

/// Takes the mark of a data root from `folder`, if it has one.
pub(crate) fn remove_version_file(folder: &FileLocation) -> Result<(), DataRootError> {
    match fs::remove_file(folder.join(VERSION_FILE).as_path()) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(DataRootError::new(folder, error)),
        _ => Ok(()),
    }
}

/// Marks `folder` as a data root with the layout of this program.
pub(crate) fn write_schema(
    files: &dyn FileService,
    folder: &FileLocation,
) -> Result<(), DataRootError> {
    files
        .save(&folder.join(VERSION_FILE), &mut |out| {
            writeln!(out, "schema = {SCHEMA}")
        })
        .map_err(|error| DataRootError::new(folder, error))
}
