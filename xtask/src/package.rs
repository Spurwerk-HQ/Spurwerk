// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask package`: the portable version for Windows (ADR-0035 rule 2).

mod archive;
mod import_table;
mod notices;
mod trial;

use std::env::consts;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::folder;
use crate::folder::FolderError;
use crate::guide;
use crate::guide::GuideError;
pub(crate) use crate::package::archive::Archive;
use crate::package::archive::ArchiveError;
use crate::package::import_table::ImportError;
use crate::package::notices::Dependencies;
use crate::package::notices::NoticeError;
use crate::package::trial::TrialError;
use crate::repository::Repository;
use crate::repository::cargo_command;
use crate::verdict::Verdict;

/// Where packages are written; Git ignores it.
const PACKAGE_FOLDER: &str = "out/package";
/// The folder in the archive. It names no version, so that a newer version unpacked over it finds
/// the same data.
const PROGRAM_FOLDER: &str = "Spurwerk";
const WINDOW_PROGRAM: &str = "spurwerk.exe";
const HEADLESS_PROGRAM: &str = "spurwerk-headless.exe";
const PROGRAMS: [&str; 2] = [WINDOW_PROGRAM, HEADLESS_PROGRAM];
/// Makes the programs keep their data beside them (ADR-0015 rule 4).
const MARKER: &str = "spurwerk.portable";

/// Files of the repository that every package holds, with their names in it.
const RESOURCES: [(&str, &str); 2] = [
    ("LICENSE.md", "LICENSE.md"),
    ("crates/theme/fonts/OFL.txt", "licences/noto-fonts.txt"),
];
/// The user guide in the archive, where the program looks for it.
const GUIDE: &str = "guide";
const NOTICES: &str = "licences/crates.txt";
const RUST_NOTICES: &str = "licences/rust-standard-library.html";

/// Why a package could not be made or tried.
#[derive(Debug, thiserror::Error)]
pub(crate) enum PackageError {
    #[error("the portable version is built on Windows only")]
    NotWindows,
    #[error("`cargo` could not run: {0}")]
    Start(#[source] io::Error),
    #[error("{0} could not be built")]
    Build(&'static str),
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
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error(transparent)]
    Guide(#[from] GuideError),
    #[error(transparent)]
    Notices(#[from] NoticeError),
    #[error(transparent)]
    Archive(#[from] ArchiveError),
    #[error(transparent)]
    Trial(#[from] TrialError),
    #[error("the result could not be written: {0}")]
    Output(#[source] io::Error),
}

/// Builds the user guide and both programs for this computer's architecture and packs them, then
/// names the file.
pub(crate) fn build_portable(
    repository: &Repository,
    out: &mut impl Write,
) -> Result<Verdict, PackageError> {
    if !cfg!(windows) {
        return Err(PackageError::NotWindows);
    }
    if guide::build(repository, out)? == Verdict::Failed {
        return Ok(Verdict::Failed);
    }
    let dependencies = Dependencies::load(repository)?;
    build(repository, WINDOW_PROGRAM, &["--bin", "spurwerk"])?;
    let headless = ["--no-default-features", "--features", "headless"];
    let headless = [&["--bin", "spurwerk-headless"][..], &headless].concat();
    build(repository, HEADLESS_PROGRAM, &headless)?;

    let mut archive = Archive::new(PROGRAM_FOLDER);
    for program in PROGRAMS {
        let content = read(&dependencies.target_folder().join("release").join(program))?;
        check_imports(program, &content)?;
        archive.add(program, content);
    }
    archive.add(MARKER, Vec::new());
    for (file, name) in RESOURCES {
        archive.add(name, read(&repository.root().join(file))?);
    }
    for (name, path) in folder::files(&repository.root().join(guide::GUIDE_FOLDER))? {
        archive.add(format!("{GUIDE}/{name}"), read(&path)?);
    }
    archive.add(NOTICES, dependencies.notices()?.into_bytes());
    archive.add(RUST_NOTICES, notices::of_rust(repository)?);

    let folder = repository.root().join(PACKAGE_FOLDER);
    fs::create_dir_all(&folder).map_err(|source| PackageError::File {
        path: folder.clone(),
        source,
    })?;
    let file = folder.join(portable_name(dependencies.version(), consts::ARCH));
    archive.write(&file)?;
    writeln!(out, "{}", file.display()).map_err(PackageError::Output)?;
    Ok(Verdict::Passed)
}

/// Unpacks the portable version `file` and starts its programs.
pub(crate) fn try_portable(file: &str, out: &mut impl Write) -> Result<Verdict, PackageError> {
    if !cfg!(windows) {
        return Err(PackageError::NotWindows);
    }
    let problems = trial::run(Path::new(file))?;
    for problem in &problems {
        writeln!(out, "{problem}").map_err(PackageError::Output)?;
    }
    Ok(if problems.is_empty() {
        Verdict::Passed
    } else {
        Verdict::Failed
    })
}

fn portable_name(version: &str, architecture: &str) -> String {
    format!("Spurwerk-{version}-{architecture}-portable.zip")
}

fn build(
    repository: &Repository,
    program: &'static str,
    options: &[&str],
) -> Result<(), PackageError> {
    let status = cargo_command(repository)
        .args(["build", "--release", "--locked", "--package", "spwk-app"])
        .args(options)
        .status()
        .map_err(PackageError::Start)?;
    if status.success() {
        Ok(())
    } else {
        Err(PackageError::Build(program))
    }
}

/// Refuses a program that needs an installed C runtime (ADR-0043 rule 6).
fn check_imports(program: &'static str, content: &[u8]) -> Result<(), PackageError> {
    let libraries = import_table::libraries(content)
        .map_err(|source| PackageError::Imports { program, source })?;
    let runtimes: Vec<String> = libraries
        .into_iter()
        .filter(|library| is_c_runtime(library))
        .collect();
    if runtimes.is_empty() {
        return Ok(());
    }
    Err(PackageError::Runtime {
        program,
        libraries: runtimes.join(", "),
    })
}

/// Whether `library` belongs to a C runtime. `api-ms-win-crt-…` stands for the Universal CRT.
fn is_c_runtime(library: &str) -> bool {
    let library = library.to_ascii_lowercase();
    ["vcruntime", "msvcp", "msvcr", "ucrtbase", "api-ms-win-crt-"]
        .iter()
        .any(|start| library.starts_with(start))
}

fn read(path: &Path) -> Result<Vec<u8>, PackageError> {
    fs::read(path).map_err(|source| PackageError::File {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_tells_version_and_architecture() {
        let name = portable_name("1.0.0-alpha.1", "aarch64");
        assert_eq!(name, "Spurwerk-1.0.0-alpha.1-aarch64-portable.zip");
    }

    #[test]
    fn tells_a_c_runtime_from_a_library_of_windows() {
        for library in [
            "VCRUNTIME140.dll",
            "vcruntime140_1.dll",
            "MSVCP140.dll",
            "api-ms-win-crt-heap-l1-1-0.dll",
            "ucrtbase.dll",
        ] {
            assert!(is_c_runtime(library), "{library}");
        }
        for library in ["KERNEL32.dll", "api-ms-win-core-synch-l1-2-0.dll"] {
            assert!(!is_c_runtime(library), "{library}");
        }
    }
}
