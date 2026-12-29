// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask package`: the packages of the desktop variant (ADR-0035).

mod app_bundle;
mod app_icon;
mod app_metadata;
mod app_signature;
mod appimage;
mod archive;
mod deb;
mod flatpak;
mod guid;
mod import_table;
mod linux;
mod macos_app;
mod msi;
mod msi_trial;
mod notices;
mod portable;
mod rpm;
mod sbom;
mod shared_library;
mod tree;
mod trial;
mod windows;

use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use crate::folder::FolderError;
use crate::guide::GuideError;
use crate::package::app_icon::IconError;
use crate::package::flatpak::BundleError;
use crate::package::import_table::ImportError;
use crate::package::msi::CompoundFileError;
use crate::package::notices::Dependencies;
use crate::package::notices::NoticeError;
use crate::package::sbom::SbomError;
use crate::package::shared_library::LibraryError;
use crate::package::trial::TrialError;
use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::repository::cargo_command;

pub(crate) use crate::package::appimage::build as build_appimage;
pub(crate) use crate::package::archive::Archive;
pub(crate) use crate::package::archive::ArchiveError;
pub(crate) use crate::package::deb::build as build_deb;
pub(crate) use crate::package::flatpak::build as build_flatpak;
pub(crate) use crate::package::flatpak::seal as seal_flatpak;
pub(crate) use crate::package::macos_app::build as build_macos_app;
pub(crate) use crate::package::msi::build as build_msi;
pub(crate) use crate::package::msi::check as try_msi;
pub(crate) use crate::package::portable::build as build_portable;
pub(crate) use crate::package::portable::check as try_portable;
pub(crate) use crate::package::rpm::build as build_rpm;
pub(crate) use crate::package::sbom::write as write_sboms;

/// Where packages are written; Git ignores it.
const PACKAGE_FOLDER: &str = "out/package";
/// Names the time of the source in seconds since 1970.
const SOURCE_TIME: &str = "SOURCE_DATE_EPOCH";
/// The oldest macOS that the programs run on (03 §4.17).
const MINIMUM_MACOS: &str = "26.0";
const LICENCE: &str = "LICENSE.md";
const FONT_LICENCE: &str = "crates/theme/fonts/OFL.txt";
pub(crate) const TABLER_LICENCE: &str = "crates/theme/icons/LICENSE";

/// Why a package could not be made or tried.
#[derive(Debug, thiserror::Error)]
pub(crate) enum PackageError {
    #[error("this package is built on {0} only")]
    Platform(&'static str),
    #[error("`{program}` could not run: {source}")]
    Start {
        program: &'static str,
        source: io::Error,
    },
    #[error("`{0}` failed")]
    Failed(&'static str),
    #[error("{0} could not be built")]
    Build(Program),
    #[error("{path} could not be read or written: {source}")]
    File { path: PathBuf, source: io::Error },
    #[error("{program}: {source}")]
    Imports {
        program: &'static str,
        source: ImportError,
    },
    #[error("{program} needs {libraries}, which Windows does not bring")]
    Runtime {
        program: &'static str,
        libraries: String,
    },
    #[error("{program}: {source}")]
    Libraries {
        program: Program,
        source: LibraryError,
    },
    #[error("the version `{0}` has no form for this package")]
    Version(String),
    #[error("the installer does not pass the checks of Windows Installer:\n{0}")]
    Validation(String),
    #[error("`{0}` is no time in seconds")]
    SourceTime(String),
    #[error("the source for WiX could not be written: {0}")]
    Source(#[from] fmt::Error),
    #[error(transparent)]
    Bundle(#[from] BundleError),
    #[error(transparent)]
    Installer(#[from] CompoundFileError),
    #[error(transparent)]
    InstallerTrial(#[from] msi_trial::TrialError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error(transparent)]
    Guide(#[from] GuideError),
    #[error(transparent)]
    Notices(#[from] NoticeError),
    #[error(transparent)]
    Icon(#[from] IconError),
    #[error(transparent)]
    Archive(#[from] ArchiveError),
    #[error(transparent)]
    Sbom(#[from] SbomError),
    #[error(transparent)]
    Trial(#[from] TrialError),
    #[error("the result could not be written: {0}")]
    Output(#[source] io::Error),
}

/// A program that the packages hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Program {
    Window,
    Headless,
}

impl Program {
    const ALL: [Self; 2] = [Self::Window, Self::Headless];

    const fn name(self) -> &'static str {
        match self {
            Self::Window => "spurwerk",
            Self::Headless => "spurwerk-headless",
        }
    }

    const fn features(self) -> &'static [&'static str] {
        match self {
            Self::Window => &[],
            Self::Headless => &["--no-default-features", "--features", "headless"],
        }
    }

    /// Builds the program for this computer's architecture and returns its content.
    fn build(
        self,
        repository: &Repository,
        dependencies: &Dependencies,
    ) -> Result<Vec<u8>, PackageError> {
        let status = cargo_command(repository)
            .args(["build", "--release", "--locked", "--package", "spwk-app"])
            .args(["--bin", self.name()])
            .args(self.features())
            // The linker reads it for macOS only.
            .env("MACOSX_DEPLOYMENT_TARGET", MINIMUM_MACOS)
            .status()
            .map_err(|source| PackageError::Start {
                program: "cargo",
                source,
            })?;
        if !status.success() {
            return Err(PackageError::Build(self));
        }
        read(&self.path(dependencies))
    }

    /// Where Cargo writes the program.
    fn path(self, dependencies: &Dependencies) -> PathBuf {
        let folder = dependencies.target_folder().join("release");
        folder
            .join(self.name())
            .with_extension(env::consts::EXE_EXTENSION)
    }
}

impl fmt::Display for Program {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

fn read(path: &Path) -> Result<Vec<u8>, PackageError> {
    fs::read(path).map_err(at(path))
}

/// Runs `command`, which starts `program`, and fails unless it succeeds.
fn run(command: &mut Command, program: &'static str) -> Result<(), PackageError> {
    let status = command
        .status()
        .map_err(|source| PackageError::Start { program, source })?;
    if status.success() {
        Ok(())
    } else {
        Err(PackageError::Failed(program))
    }
}

/// The time that the packages name: `SOURCE_DATE_EPOCH`, or that of the commit.
fn source_time(repository: &Repository) -> Result<u64, PackageError> {
    let time = match env::var(SOURCE_TIME) {
        Ok(time) => time,
        Err(_) => repository.git(&["log", "-1", "--format=%ct"])?,
    };
    let time = time.trim();
    time.parse()
        .map_err(|_not_a_number| PackageError::SourceTime(time.to_owned()))
}

/// Creates the folder for packages below the repository.
fn package_folder(repository: &Repository) -> Result<PathBuf, PackageError> {
    let folder = repository.root().join(PACKAGE_FOLDER);
    fs::create_dir_all(&folder).map_err(at(&folder))?;
    Ok(folder)
}

fn at(path: &Path) -> impl FnOnce(io::Error) -> PackageError {
    let path = path.to_path_buf();
    |source| PackageError::File { path, source }
}
