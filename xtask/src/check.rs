// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask check`: every check of the repository in one run.

use std::env;
use std::ffi::OsString;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::process::ExitStatus;

use crate::changelog_fragment::Fragment;
use crate::changelog_fragment::FragmentError;
use crate::finding::Finding;
use crate::licence_header;
use crate::repository::Repository;
use crate::repository::RepositoryError;

const FRAGMENT_FOLDER: &str = "changelog.d/";
const FRAGMENT_README: &str = "README.md";

/// One check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    LicenceHeaders,
    ChangelogFragments,
    Format,
    Clippy,
    Rustdoc,
    Tests,
    Dependencies,
}

/// Why a check did not pass.
#[derive(Debug, thiserror::Error)]
enum StepError {
    #[error("`cargo` could not run: {0}")]
    Start(#[from] io::Error),
    #[error("`cargo {command}` ended with {status}")]
    Command { command: String, status: ExitStatus },
    #[error("{}", list(.0))]
    Findings(Vec<Finding>),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Whether every check passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Passed,
    Failed,
}

/// Runs every check, reports each failure to `out` and goes on after one.
///
/// # Errors
///
/// Returns an error only when `out` cannot be written.
pub(crate) fn run(repository: &Repository, out: &mut impl Write) -> io::Result<Verdict> {
    let mut failed = Vec::new();
    for step in Step::ALL {
        writeln!(out, "== {}", step.name())?;
        if let Err(error) = step.run(repository) {
            writeln!(out, "{error}")?;
            failed.push(step.name());
        }
    }
    if failed.is_empty() {
        writeln!(out, "== all checks passed")?;
        return Ok(Verdict::Passed);
    }
    writeln!(out, "== failed: {}", failed.join(", "))?;
    Ok(Verdict::Failed)
}

impl Step {
    /// Every check, the quick ones first.
    const ALL: [Self; 7] = [
        Self::LicenceHeaders,
        Self::ChangelogFragments,
        Self::Format,
        Self::Clippy,
        Self::Rustdoc,
        Self::Tests,
        Self::Dependencies,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::LicenceHeaders => "licence headers",
            Self::ChangelogFragments => "changelog fragments",
            Self::Format => "format",
            Self::Clippy => "clippy",
            Self::Rustdoc => "rustdoc",
            Self::Tests => "tests",
            Self::Dependencies => "cargo-deny",
        }
    }

    fn run(self, repository: &Repository) -> Result<(), StepError> {
        match self {
            Self::LicenceHeaders => check_licence_headers(repository),
            Self::ChangelogFragments => check_changelog_fragments(repository),
            Self::Format => cargo(repository, "fmt --all --check", None),
            Self::Clippy => cargo(
                repository,
                "clippy --workspace --all-targets --locked -- -D warnings",
                None,
            ),
            Self::Rustdoc => cargo(
                repository,
                "doc --workspace --no-deps --document-private-items --locked",
                Some(("RUSTDOCFLAGS", "-D warnings")),
            ),
            Self::Tests => cargo(repository, "test --workspace --locked", None),
            Self::Dependencies => cargo(repository, "deny --locked check", None),
        }
    }
}

/// Runs `cargo` with the space-separated `arguments` and shows its output.
fn cargo(
    repository: &Repository,
    arguments: &str,
    variable: Option<(&str, &str)>,
) -> Result<(), StepError> {
    let program = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let status = Command::new(program)
        .args(arguments.split(' '))
        .envs(variable)
        .current_dir(repository.root())
        .status()?;
    if status.success() {
        return Ok(());
    }
    Err(StepError::Command {
        command: arguments.to_owned(),
        status,
    })
}

fn check_licence_headers(repository: &Repository) -> Result<(), StepError> {
    let mut findings = Vec::new();
    for file in repository.files()?.iter().filter(|file| {
        Path::new(file)
            .extension()
            .is_some_and(|extension| extension == "rs")
    }) {
        findings.extend(licence_header::check(file, &repository.read(file)?));
    }
    into_result(findings)
}

fn check_changelog_fragments(repository: &Repository) -> Result<(), StepError> {
    let mut findings = Vec::new();
    for file in repository.files()? {
        let Some(name) = file.strip_prefix(FRAGMENT_FOLDER) else {
            continue;
        };
        if name == FRAGMENT_README {
            continue;
        }
        if let Err(error) = Fragment::parse(name, &repository.read(&file)?) {
            findings.push(fragment_finding(file, error));
        }
    }
    into_result(findings)
}

fn fragment_finding(file: String, error: FragmentError) -> Finding {
    let line = match error {
        FragmentError::Name | FragmentError::Section => 1,
        FragmentError::MissingBlankLine | FragmentError::NoItem => 2,
        FragmentError::Line { line } => line,
    };
    Finding {
        file,
        line,
        message: error.to_string(),
    }
}

fn into_result(findings: Vec<Finding>) -> Result<(), StepError> {
    if findings.is_empty() {
        Ok(())
    } else {
        Err(StepError::Findings(findings))
    }
}

fn list(findings: &[Finding]) -> String {
    let lines: Vec<String> = findings.iter().map(Finding::to_string).collect();
    lines.join("\n")
}
