// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask fuzz`: the fuzz targets of the parsers of untrusted input (ADR-0018).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::io::Write;

use serde::Deserialize;

use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::repository::cargo_command;
use crate::verdict::Verdict;

/// The manifest of the fuzz workspace.
pub(crate) const MANIFEST: &str = "fuzz/Cargo.toml";
/// Where a run keeps the inputs it finds, one folder per target; Git ignores it.
const FOUND_FOLDER: &str = "out/fuzz";
const SEED_FOLDER: &str = "fuzz/corpus";

/// What every target depends on: the targets themselves, the compiler and the job that runs them.
const SHARED: [&str; 3] = ["fuzz/", "rust-toolchain.toml", ".github/workflows/fuzz.yml"];

/// The longest input in bytes, which keeps many runs per second.
const MAX_INPUT_BYTES: u32 = 16 * 1024;
/// How many seconds one input may take before it counts as a hang.
const INPUT_TIMEOUT: u32 = 10;

/// Why a command for fuzzing could not do its work.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FuzzError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error("`cargo` could not run: {0}")]
    Start(#[source] io::Error),
    #[error("`cargo metadata` failed for {MANIFEST}: {0}")]
    CargoFailed(String),
    #[error("{MANIFEST} is not valid: {0}")]
    Manifest(#[source] serde_json::Error),
    #[error("{MANIFEST} has no fuzz target `{0}`")]
    UnknownTarget(String),
    #[error("{FOUND_FOLDER} could not be created: {0}")]
    Folder(#[source] io::Error),
    #[error("the result could not be written: {0}")]
    Output(#[source] io::Error),
}

/// The programs of the fuzz workspace and the parsers they feed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FuzzWorkspace {
    programs: Vec<String>,
    /// The folders of the parsers by target.
    parsers: BTreeMap<String, Vec<String>>,
}

impl FuzzWorkspace {
    /// Reads the manifest of the fuzz workspace.
    pub(crate) fn load(repository: &Repository) -> Result<Self, FuzzError> {
        let output = cargo_command(repository)
            .args(["metadata", "--no-deps", "--locked", "--format-version", "1"])
            .args(["--manifest-path", MANIFEST])
            .output()
            .map_err(FuzzError::Start)?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Err(FuzzError::CargoFailed(message));
        }
        Self::parse(&output.stdout)
    }

    fn parse(metadata: &[u8]) -> Result<Self, FuzzError> {
        #[derive(Deserialize)]
        struct Metadata {
            packages: [Package; 1],
        }
        #[derive(Deserialize)]
        struct Package {
            targets: Vec<Program>,
            metadata: Tables,
        }
        #[derive(Deserialize)]
        struct Program {
            name: String,
            kind: Vec<String>,
        }
        #[derive(Deserialize)]
        struct Tables {
            spwk: Table,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Table {
            parsers: BTreeMap<String, Vec<String>>,
        }

        let metadata: Metadata = serde_json::from_slice(metadata).map_err(FuzzError::Manifest)?;
        let [package] = metadata.packages;
        Ok(Self {
            programs: package
                .targets
                .into_iter()
                // The library holds what the targets share.
                .filter(|target| target.kind.iter().any(|kind| kind == "bin"))
                .map(|program| program.name)
                .collect(),
            parsers: package.metadata.spwk.parsers,
        })
    }

    /// What is wrong with the targets, given the files of the repository.
    pub(crate) fn problems(&self, files: &[String]) -> Vec<String> {
        let mut problems = Vec::new();
        let holds_files = |folder: &str| {
            folder.ends_with('/') && files.iter().any(|file| file.starts_with(folder))
        };
        for program in &self.programs {
            if !self.parsers.contains_key(program) {
                problems.push(format!("the fuzz target `{program}` names no parser"));
            }
            let seeds = format!("{SEED_FOLDER}/{program}/");
            if !holds_files(&seeds) {
                problems.push(format!(
                    "the fuzz target `{program}` has no seeds in {seeds}"
                ));
            }
        }
        for (target, folders) in &self.parsers {
            if !self.programs.contains(target) {
                problems.push(format!("the fuzz target `{target}` has no program"));
            }
            if folders.is_empty() {
                problems.push(format!("the fuzz target `{target}` names no parser"));
            }
            for folder in folders.iter().filter(|folder| !holds_files(folder)) {
                problems.push(format!(
                    "`{folder}` of the fuzz target `{target}` is no folder"
                ));
            }
        }
        problems
    }

    /// The targets that a change of the files `changed` can break.
    fn affected(&self, changed: &[&str]) -> Vec<&str> {
        let touches = |place: &str| changed.iter().any(|file| file.starts_with(place));
        let all = SHARED.into_iter().any(touches);
        self.parsers
            .iter()
            .filter(|(_, folders)| all || folders.iter().any(|folder| touches(folder)))
            .map(|(target, _)| target.as_str())
            .collect()
    }
}

/// Writes the names of the targets as a JSON array: every one, or those that the commits of
/// `range`, such as `origin/main...HEAD`, can break.
pub(crate) fn list(
    repository: &Repository,
    range: Option<&str>,
    out: &mut impl Write,
) -> Result<Verdict, FuzzError> {
    let workspace = FuzzWorkspace::load(repository)?;
    let names: Vec<&str> = match range {
        None => workspace.parsers.keys().map(String::as_str).collect(),
        Some(range) => {
            let options = ["diff", "--name-only", "--no-renames", "-z"];
            let changed =
                repository.git(&[&options[..], &["--end-of-options", range, "--"]].concat())?;
            workspace.affected(&changed.split_terminator('\0').collect::<Vec<_>>())
        }
    };
    let names = serde_json::to_string(&names).map_err(|error| FuzzError::Output(error.into()))?;
    writeln!(out, "{names}").map_err(FuzzError::Output)?;
    Ok(Verdict::Passed)
}

/// Runs `target` for `seconds`, from its seeds and from what earlier runs found.
pub(crate) fn run(
    repository: &Repository,
    target: &str,
    seconds: &str,
) -> Result<Verdict, FuzzError> {
    let workspace = FuzzWorkspace::load(repository)?;
    if !workspace.parsers.contains_key(target) {
        return Err(FuzzError::UnknownTarget(target.to_owned()));
    }
    let found = format!("{FOUND_FOLDER}/{target}");
    fs::create_dir_all(repository.root().join(&found)).map_err(FuzzError::Folder)?;
    let status = cargo_command(repository)
        .args([
            "fuzz",
            "run",
            "--fuzz-dir",
            "fuzz",
            "--sanitizer",
            "none",
            target,
        ])
        .args([found, format!("{SEED_FOLDER}/{target}")])
        .arg("--")
        .arg(format!("-max_total_time={seconds}"))
        .arg(format!("-max_len={MAX_INPUT_BYTES}"))
        .arg(format!("-timeout={INPUT_TIMEOUT}"))
        .status()
        .map_err(FuzzError::Start)?;
    Ok(if status.success() {
        Verdict::Passed
    } else {
        Verdict::Failed
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const METADATA: &str = r#"{"packages": [{
        "name": "spwk-fuzz",
        "targets": [
            {"name": "spwk_fuzz", "kind": ["lib"]},
            {"name": "theme", "kind": ["bin"]},
            {"name": "zip", "kind": ["bin"]}
        ],
        "metadata": {"cargo-fuzz": true, "spwk": {"parsers": {
            "theme": ["crates/theme/"], "zip": ["crates/store/", "crates/zip/"]
        }}}
    }]}"#;

    fn workspace() -> FuzzWorkspace {
        FuzzWorkspace::parse(METADATA.as_bytes()).unwrap()
    }

    fn affected(changed: &[&str]) -> Vec<String> {
        let workspace = workspace();
        let names = workspace.affected(changed);
        names.into_iter().map(str::to_owned).collect()
    }

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().copied().map(str::to_owned).collect()
    }

    #[test]
    fn a_change_runs_the_targets_of_its_parsers() {
        assert_eq!(affected(&["crates/zip/src/lib.rs", "README.md"]), ["zip"]);
        assert_eq!(affected(&["crates/theme/Cargo.toml"]), ["theme"]);
        assert_eq!(affected(&["crates/theme-tools/src/lib.rs"]), [""; 0]);
    }

    #[test]
    fn a_change_of_what_all_share_runs_every_target() {
        assert_eq!(affected(&["fuzz/Cargo.lock"]), ["theme", "zip"]);
        assert_eq!(affected(&["rust-toolchain.toml"]), ["theme", "zip"]);
    }

    #[test]
    fn a_complete_workspace_has_no_problem() {
        let files = files(&[
            "fuzz/corpus/theme/a.txt",
            "fuzz/corpus/zip/a.zip",
            "crates/theme/src/lib.rs",
            "crates/store/src/lib.rs",
            "crates/zip/src/lib.rs",
        ]);
        assert_eq!(workspace().problems(&files), [""; 0]);
    }

    #[test]
    fn targets_without_seeds_parsers_or_programs_are_found() {
        let mut workspace = workspace();
        workspace.programs = files(&["theme", "new"]);
        let files = files(&["fuzz/corpus/theme/a.txt", "crates/theme/src/lib.rs"]);
        let expected = [
            "the fuzz target `new` names no parser",
            "the fuzz target `new` has no seeds in fuzz/corpus/new/",
            "the fuzz target `zip` has no program",
            "`crates/store/` of the fuzz target `zip` is no folder",
            "`crates/zip/` of the fuzz target `zip` is no folder",
        ];
        assert_eq!(workspace.problems(&files), expected);
    }
}
