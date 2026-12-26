// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The portable version for Windows (ADR-0035 rule 2).

use std::env::consts;
use std::io::Write;
use std::path::Path;

use crate::guide;
use crate::package::Archive;
use crate::package::PackageError;
use crate::package::notices::Dependencies;
use crate::package::package_folder;
use crate::package::trial;
use crate::package::windows;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// The folder in the archive. It names no version, so that a newer version unpacked over it finds
/// the same data.
pub(super) const PROGRAM_FOLDER: &str = "Spurwerk";
/// Makes the programs keep their data beside them (ADR-0015 rule 4).
const MARKER: &str = "spurwerk.portable";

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
    for (name, content) in windows::installation(repository, &dependencies, &[])? {
        archive.add(name, content);
    }
    archive.add(MARKER, Vec::new());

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_tells_version_and_architecture() {
        let name = portable_name("1.0.0-alpha.1", "aarch64");
        assert_eq!(name, "Spurwerk-1.0.0-alpha.1-aarch64-portable.zip");
    }
}
