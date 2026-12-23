// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The portable version for Windows (ADR-0035 rule 2).

use std::env::consts;
use std::io::Write;
use std::path::Path;

use crate::folder;
use crate::guide;
use crate::package::Archive;
use crate::package::FONT_LICENCE;
use crate::package::LICENCE;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::import_table;
use crate::package::notices;
use crate::package::notices::Dependencies;
use crate::package::package_folder;
use crate::package::read;
use crate::package::trial;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// The folder in the archive. It names no version, so that a newer version unpacked over it finds
/// the same data.
pub(super) const PROGRAM_FOLDER: &str = "Spurwerk";
pub(super) const WINDOW_PROGRAM: &str = "spurwerk.exe";
pub(super) const HEADLESS_PROGRAM: &str = "spurwerk-headless.exe";
/// Makes the programs keep their data beside them (ADR-0015 rule 4).
const MARKER: &str = "spurwerk.portable";

/// Files of the repository that the archive holds, with their names in it.
const RESOURCES: [(&str, &str); 2] = [
    (LICENCE, "LICENSE.md"),
    (FONT_LICENCE, "licences/noto-fonts.txt"),
];
/// The user guide in the archive, where the program looks for it.
pub(super) const GUIDE: &str = "guide";
const NOTICES: &str = "licences/crates.txt";
const RUST_NOTICES: &str = "licences/rust-standard-library.html";

/// Builds the user guide and both programs for this computer's architecture and packs them, then
/// names the file.
pub(crate) fn build(
    repository: &Repository,
    out: &mut impl Write,
) -> Result<Verdict, PackageError> {
    if !cfg!(windows) {
        return Err(PackageError::Platform("Windows"));
    }
    if guide::build(repository, out)? == Verdict::Failed {
        return Ok(Verdict::Failed);
    }
    let dependencies = Dependencies::load(repository)?;
    let mut archive = Archive::new(PROGRAM_FOLDER);
    for (program, name) in [
        (Program::Window, WINDOW_PROGRAM),
        (Program::Headless, HEADLESS_PROGRAM),
    ] {
        let content = program.build(repository, &dependencies)?;
        check_imports(name, &content)?;
        archive.add(name, content);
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

    let name = portable_name(dependencies.version(), consts::ARCH);
    let file = package_folder(repository)?.join(name);
    archive.write(&file)?;
    writeln!(out, "{}", file.display()).map_err(PackageError::Output)?;
    Ok(Verdict::Passed)
}

/// Unpacks the portable version `file` and starts its programs.
pub(crate) fn check(file: &str, out: &mut impl Write) -> Result<Verdict, PackageError> {
    if !cfg!(windows) {
        return Err(PackageError::Platform("Windows"));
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
