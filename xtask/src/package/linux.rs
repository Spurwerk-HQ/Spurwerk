// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files that a package for a Linux distribution installs.

use crate::folder;
use crate::guide;
use crate::package::FONT_LICENCE;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::notices;
use crate::package::notices::Dependencies;
use crate::package::read;
use crate::package::shared_library;
use crate::package::shared_library::Version;
use crate::repository::Repository;

const SOURCE: &str = "packaging/linux";
/// The identifier of the desktop application (ADR-0017).
const APP_ID: &str = "org.spurwerk.spurwerk";
const ICON: &str = "branding/spurwerk-app-icon.svg";
const CHANGELOG: &str = "CHANGELOG.md";
/// Where the program looks for the guide, seen from its own folder `usr/bin`.
const GUIDE: &str = "usr/share/spurwerk/guide";
const DOCUMENTS: &str = "usr/share/doc/spurwerk";

/// How a file is installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FileKind {
    Program,
    Data,
    /// Data that `gzip` packs, which adds `.gz` to its name.
    Packed,
}

/// A file with its path below the root of the system.
#[derive(Debug)]
pub(super) struct InstalledFile {
    pub(super) path: String,
    pub(super) content: Vec<u8>,
    pub(super) kind: FileKind,
}

impl InstalledFile {
    pub(super) const fn new(path: String, kind: FileKind, content: Vec<u8>) -> Self {
        Self {
            path,
            content,
            kind,
        }
    }
}

/// Everything that a package installs.
#[derive(Debug)]
pub(super) struct Installation {
    pub(super) files: Vec<InstalledFile>,
    /// The oldest C library that the programs run with.
    pub(super) c_library: Version,
}

/// Where a package installs `program`.
pub(super) fn program_path(program: Program) -> String {
    format!("usr/bin/{program}")
}

/// Where a package installs the launcher entry.
pub(super) fn launcher_path() -> String {
    format!("usr/share/applications/{APP_ID}.desktop")
}

/// Where a package installs the icon that the launcher entry names.
pub(super) fn icon_path() -> String {
    format!("usr/share/icons/hicolor/scalable/apps/{APP_ID}.svg")
}

/// Builds `programs` and collects them with the guide, which has to be built already.
pub(super) fn installation(
    repository: &Repository,
    dependencies: &Dependencies,
    programs: &[Program],
) -> Result<Installation, PackageError> {
    let (mut files, c_library) = build(repository, dependencies, programs)?;
    let guide = repository.root().join(guide::GUIDE_FOLDER);
    for (name, path) in folder::files(&guide)? {
        let path_in_package = format!("{GUIDE}/{name}");
        files.push(InstalledFile::new(
            path_in_package,
            FileKind::Data,
            read(&path)?,
        ));
    }
    for (file, path, kind) in resources(programs) {
        let content = read(&repository.root().join(file))?;
        files.push(InstalledFile::new(path, kind, content));
    }
    for (name, content) in [
        ("crates.txt", dependencies.notices()?.into_bytes()),
        ("rust-standard-library.html", notices::of_rust(repository)?),
    ] {
        let path = format!("{DOCUMENTS}/{name}");
        files.push(InstalledFile::new(path, FileKind::Packed, content));
    }
    Ok(Installation { files, c_library })
}

fn build(
    repository: &Repository,
    dependencies: &Dependencies,
    programs: &[Program],
) -> Result<(Vec<InstalledFile>, Version), PackageError> {
    let mut files = Vec::new();
    let mut c_library = Version::OLDEST;
    for &program in programs {
        let content = program.build(repository, dependencies)?;
        let needed = shared_library::c_library(program, &program.path(dependencies))
            .map_err(|source| PackageError::Libraries { program, source })?;
        c_library = c_library.max(needed);
        files.push(InstalledFile::new(
            program_path(program),
            FileKind::Program,
            content,
        ));
    }
    Ok((files, c_library))
}

/// Files of the repository with their path in a package with `programs`.
fn resources(programs: &[Program]) -> Vec<(String, String, FileKind)> {
    let mut resources = vec![
        (
            format!("{SOURCE}/{APP_ID}.desktop"),
            launcher_path(),
            FileKind::Data,
        ),
        (ICON.to_owned(), icon_path(), FileKind::Data),
        (
            format!("{SOURCE}/copyright"),
            format!("{DOCUMENTS}/copyright"),
            FileKind::Data,
        ),
        (
            FONT_LICENCE.to_owned(),
            format!("{DOCUMENTS}/noto-fonts.txt"),
            FileKind::Data,
        ),
        (
            CHANGELOG.to_owned(),
            format!("{DOCUMENTS}/changelog"),
            FileKind::Packed,
        ),
    ];
    resources.extend(programs.iter().map(|program| {
        (
            format!("{SOURCE}/{program}.1"),
            format!("usr/share/man/man1/{program}.1"),
            FileKind::Packed,
        )
    }));
    resources
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_resource_is_in_the_repository() {
        let repository = Repository::of_this_crate();
        for (file, _, _) in resources(&Program::ALL) {
            assert!(repository.root().join(&file).is_file(), "{file}");
        }
    }
}
