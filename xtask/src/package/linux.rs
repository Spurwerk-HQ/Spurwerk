// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files that a package for a Linux distribution installs.

use crate::folder;
use crate::guide;
use crate::package::FONT_LICENCE;
use crate::package::LICENCE;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::TABLER_LICENCE;
use crate::package::app_icon;
use crate::package::app_metadata;
use crate::package::notices;
use crate::package::notices::Dependencies;
use crate::package::read;
use crate::package::shared_library;
use crate::package::shared_library::Version;
use crate::package::tree::FileKind;
use crate::package::tree::InstalledFile;
use crate::repository::Repository;

pub(super) const SOURCE: &str = "packaging/linux";
/// The identifier of the desktop application (ADR-0017).
pub(super) const APP_ID: &str = "org.spurwerk.spurwerk";
const CHANGELOG: &str = "CHANGELOG.md";
/// Where the program looks for the guide, seen from its own folder `usr/bin`.
pub(super) const GUIDE: &str = "usr/share/doc/spurwerk/guide";
const DOCUMENTS: &str = "usr/share/doc/spurwerk";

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
    files.push(app_metadata::file(repository, dependencies.version())?);
    for (name, content) in [
        ("crates.txt", dependencies.notices(&[])?.into_bytes()),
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
        (app_icon::MASTER.to_owned(), icon_path(), FileKind::Data),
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
            TABLER_LICENCE.to_owned(),
            format!("{DOCUMENTS}/tabler-icons.txt"),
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

/// The name of a package that is a single file for every distribution (ADR-0017).
pub(super) fn file_name(
    version: &str,
    architecture: &str,
    ending: &str,
) -> Result<String, PackageError> {
    match architecture {
        "x86_64" | "aarch64" => Ok(format!("Spurwerk-{version}-{architecture}.{ending}\n")),
        _ => Err(PackageError::Platform("x86-64 and arm64")),
    }
}

/// The version for `dpkg` and `rpm`, which sort `1.0.0~beta.2` before `1.0.0`.
pub(super) fn package_version(version: &str) -> Result<String, PackageError> {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b".-".contains(&byte);
    let (release, pre_release) = version.split_once('-').unwrap_or((version, ""));
    if !version.bytes().all(allowed) || pre_release.contains('-') {
        return Err(PackageError::Version(version.to_owned()));
    }
    Ok(if pre_release.is_empty() {
        release.to_owned()
    } else {
        format!("{release}~{pre_release}")
    })
}

/// The full text of Spurwerk's licence, which Debian brings itself.
pub(super) fn licence(repository: &Repository) -> Result<InstalledFile, PackageError> {
    let path = format!("{DOCUMENTS}/{LICENCE}");
    let content = read(&repository.root().join(LICENCE))?;
    Ok(InstalledFile::new(path, FileKind::Data, content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pre_release_comes_before_its_release() {
        let version = |text| package_version(text).unwrap();
        assert_eq!(version("1.0.0"), "1.0.0");
        assert_eq!(version("1.0.0-beta.2"), "1.0.0~beta.2");
        for wrong in ["1.0.0-a-b", "1.0.0+build", "1.0 0"] {
            assert!(package_version(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn the_name_has_the_version_and_the_architecture() {
        let name_of = |architecture| file_name("1.0.0-beta.2", architecture, "AppImage");
        let expected = "Spurwerk-1.0.0-beta.2-aarch64.AppImage\n";
        assert_eq!(name_of("aarch64").unwrap(), expected);
        assert!(name_of("riscv64").is_err());
    }

    #[test]
    fn tabler_icons_ship_with_their_notice() {
        let destination = format!("{DOCUMENTS}/tabler-icons.txt");
        let files = resources(&Program::ALL);
        let (source, _, _) = files
            .iter()
            .find(|(_, path, _)| *path == destination)
            .unwrap();
        let notice =
            std::fs::read_to_string(Repository::of_this_crate().root().join(source)).unwrap();
        assert!(notice.contains("Copyright (c) 2020-2026 Paweł Kuna"));
        assert!(notice.contains("MIT License"));
    }

    #[test]
    fn every_resource_is_in_the_repository() {
        let repository = Repository::of_this_crate();
        for (file, _, _) in resources(&Program::ALL) {
            assert!(repository.root().join(&file).is_file(), "{file}");
        }
    }
}
