// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What both packages for Windows install.

use crate::folder;
use crate::guide;
use crate::package::FONT_LICENCE;
use crate::package::LICENCE;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::TABLER_LICENCE;
use crate::package::import_table;
use crate::package::notices;
use crate::package::notices::Dependencies;
use crate::package::read;
use crate::repository::Repository;

pub(super) const WINDOW_PROGRAM: &str = "spurwerk.exe";
pub(super) const HEADLESS_PROGRAM: &str = "spurwerk-headless.exe";
/// The user guide, where the program looks for it.
pub(super) const GUIDE: &str = "guide";

/// Files of the repository, with their names in the installation.
const RESOURCES: [(&str, &str); 3] = [
    (LICENCE, "LICENSE.md"),
    (FONT_LICENCE, "licences/noto-fonts.txt"),
    (TABLER_LICENCE, "licences/tabler-icons.txt"),
];
const NOTICES: &str = "licences/crates.txt";
const RUST_NOTICES: &str = "licences/rust-standard-library.html";

/// A file with its path in the installation, with `/` between folders.
pub(super) type File = (String, Vec<u8>);

/// Builds both programs and collects them with the guide, which has to be built already. The notices
/// name what goes into the crates `further` as well.
pub(super) fn installation(
    repository: &Repository,
    dependencies: &Dependencies,
    further: &[&str],
) -> Result<Vec<File>, PackageError> {
    let mut files = Vec::new();
    for (program, name) in [
        (Program::Window, WINDOW_PROGRAM),
        (Program::Headless, HEADLESS_PROGRAM),
    ] {
        let content = program.build(repository, dependencies)?;
        check_imports(name, &content)?;
        files.push((name.to_owned(), content));
    }
    for (file, name) in RESOURCES {
        files.push((name.to_owned(), read(&repository.root().join(file))?));
    }
    for (name, path) in folder::files(&repository.root().join(guide::GUIDE_FOLDER))? {
        files.push((format!("{GUIDE}/{name}"), read(&path)?));
    }
    files.push((
        NOTICES.to_owned(),
        dependencies.notices(further)?.into_bytes(),
    ));
    files.push((RUST_NOTICES.to_owned(), notices::of_rust(repository)?));
    Ok(files)
}

/// Refuses a program that needs an installed C runtime (ADR-0043 rule 6).
pub(super) fn check_imports(program: &'static str, content: &[u8]) -> Result<(), PackageError> {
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
