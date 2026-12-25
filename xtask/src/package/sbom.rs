// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask sbom`: the parts of every package as `CycloneDX` (ADR-0035 rule 6, O-46).

mod bill;
mod extra_part;
mod package_file;
mod program_bills;

use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::folder;
use crate::package::PackageError;
use crate::package::at;
use crate::package::sbom::bill::Bill;
use crate::package::sbom::extra_part::ExtraPart;
use crate::package::sbom::package_file::PackageFile;
use crate::package::sbom::program_bills::ProgramBills;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// How the file with the parts of a package ends.
const ENDING: &str = ".cdx.json";
/// The version of the packages.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Why the parts of a package could not be written down.
#[derive(Debug, thiserror::Error)]
pub(crate) enum SbomError {
    #[error("`cargo cyclonedx` could not run: {0}")]
    Start(#[source] io::Error),
    #[error("`cargo cyclonedx` failed: {0}")]
    Failed(String),
    #[error("`cargo cyclonedx` wrote nothing for {0}")]
    NoProgram(&'static str),
    #[error("{path} is no CycloneDX in JSON: {source}")]
    Read {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("the parts could not be written as JSON: {0}")]
    Write(#[source] serde_json::Error),
    #[error("{0} is no package of Spurwerk")]
    UnknownFile(String),
    #[error("the parts of {0} name a path on this computer")]
    LocalPath(String),
    #[error("the folder holds no package")]
    NoPackage,
}

/// Writes the parts of every package in `folder` into a file beside it.
pub(crate) fn write(
    repository: &Repository,
    folder: &Path,
    out: &mut impl Write,
) -> Result<Verdict, PackageError> {
    let mut packages = Vec::new();
    for (name, path) in folder::files(folder)? {
        if !name.ends_with(ENDING) {
            let package = PackageFile::parse(&name).ok_or(SbomError::UnknownFile(name))?;
            packages.push((package, path));
        }
    }
    if packages.is_empty() {
        return Err(SbomError::NoPackage.into());
    }
    let extra_parts = extra_part::load(repository)?;
    let mut programs = ProgramBills::new(repository)?;
    for (package, path) in packages {
        let text = describe(&package, &mut programs, &extra_parts)?;
        let mut file = path.into_os_string();
        file.push(ENDING);
        let file = PathBuf::from(file);
        fs::write(&file, text).map_err(at(&file))?;
        writeln!(out, "{}", file.display()).map_err(PackageError::Output)?;
    }
    Ok(Verdict::Passed)
}

fn describe(
    package: &PackageFile,
    programs: &mut ProgramBills<'_>,
    extra_parts: &[ExtraPart],
) -> Result<String, PackageError> {
    let mut bill = Bill::default();
    for program in package.kind().programs(VERSION) {
        bill.add_program(program.name(), programs.of(program, package.target())?);
    }
    for part in extra_parts {
        if part.belongs_to(package) {
            bill.add_part(part.component().clone());
        }
    }
    let text = bill
        .write(package.name(), VERSION, programs.time())
        .map_err(SbomError::Write)?;
    if text.contains("file://") {
        return Err(SbomError::LocalPath(package.name().to_owned()).into());
    }
    Ok(text)
}
