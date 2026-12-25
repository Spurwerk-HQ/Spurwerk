// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts of the programs, as `cargo cyclonedx` finds them.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use crate::folder;
use crate::package::PackageError;
use crate::package::Program;
use crate::package::SOURCE_TIME;
use crate::package::at;
use crate::package::sbom::ENDING;
use crate::package::sbom::SbomError;
use crate::package::sbom::bill::ProgramBill;
use crate::package::sbom::package_file::PackedProgram;
use crate::package::source_time;
use crate::repository::Repository;
use crate::repository::cargo_command;

const MANIFEST: &str = "crates/app/Cargo.toml";
/// The folders below which `cargo cyclonedx` writes its results beside the manifests.
const RESULT_FOLDERS: [&str; 2] = ["crates", "xtask"];
/// What it appends to the name of a program.
const PROGRAM_ENDING: &str = "_bin";
const EDITION: &str = "1.7";

/// The features that a program is built with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Features {
    Default,
    Headless,
}

/// Runs `cargo cyclonedx` once for each target and set of features.
#[derive(Debug)]
pub(super) struct ProgramBills<'a> {
    repository: &'a Repository,
    time: u64,
    known: BTreeMap<(&'static str, Features), BTreeMap<String, ProgramBill>>,
}

impl Features {
    const fn of(program: PackedProgram) -> Self {
        match program {
            PackedProgram::Spurwerk(Program::Headless) => Self::Headless,
            PackedProgram::Spurwerk(Program::Window) | PackedProgram::PathHelper(_) => {
                Self::Default
            }
        }
    }

    const fn arguments(self) -> &'static [&'static str] {
        match self {
            Self::Default => Program::Window.features(),
            Self::Headless => Program::Headless.features(),
        }
    }
}

impl<'a> ProgramBills<'a> {
    pub(super) fn new(repository: &'a Repository) -> Result<Self, PackageError> {
        Ok(Self {
            repository,
            time: source_time(repository)?,
            known: BTreeMap::new(),
        })
    }

    /// The time that the packages name, in seconds since 1970.
    pub(super) const fn time(&self) -> u64 {
        self.time
    }

    pub(super) fn of(
        &mut self,
        program: PackedProgram,
        target: &'static str,
    ) -> Result<&ProgramBill, PackageError> {
        let key = (target, Features::of(program));
        if !self.known.contains_key(&key) {
            let bills = self.collect(target, key.1)?;
            self.known.insert(key, bills);
        }
        let bill = self
            .known
            .get(&key)
            .and_then(|bills| bills.get(program.name()));
        Ok(bill.ok_or(SbomError::NoProgram(program.name()))?)
    }

    fn collect(
        &self,
        target: &str,
        features: Features,
    ) -> Result<BTreeMap<String, ProgramBill>, PackageError> {
        self.take_results()?;
        let output = cargo_command(self.repository)
            .args(["cyclonedx", "--manifest-path", MANIFEST])
            .args(["--format", "json", "--spec-version", EDITION])
            .args(["--describe", "binaries", "--no-build-deps"])
            .args(["--target", target])
            .args(features.arguments())
            .env(SOURCE_TIME, self.time.to_string())
            .output()
            .map_err(SbomError::Start)?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr);
            return Err(SbomError::Failed(message.trim().to_owned()).into());
        }
        let mut bills = BTreeMap::new();
        for (name, path, text) in self.take_results()? {
            let bill = ProgramBill::parse(&text);
            let bill = bill.map_err(|source| SbomError::Read { path, source })?;
            bills.insert(name, bill);
        }
        Ok(bills)
    }

    /// Takes the results out of the source tree: the program, the file and its text.
    fn take_results(&self) -> Result<Vec<(String, PathBuf, String)>, PackageError> {
        let mut results = Vec::new();
        for folder in RESULT_FOLDERS {
            for (_, path) in folder::files(&self.repository.root().join(folder))? {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let Some(name) = name.strip_suffix(ENDING) else {
                    continue;
                };
                let name = name.strip_suffix(PROGRAM_ENDING).unwrap_or(name).to_owned();
                let text = fs::read_to_string(&path).map_err(at(&path))?;
                fs::remove_file(&path).map_err(at(&path))?;
                results.push((name, path, text));
            }
        }
        Ok(results)
    }
}
