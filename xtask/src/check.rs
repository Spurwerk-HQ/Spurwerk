// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask check`: every check of the repository in one run.

mod architecture;
mod format_guard;
mod gallery;
mod inline_text;
mod issue_form;
mod licence_header;
mod link;
mod look_literal;
mod message;
mod pdf_conformance;
mod platform_api;
mod view_code;

use std::ffi::OsStr;
use std::io;
use std::io::Write;
use std::path::Path;
use std::process::ExitStatus;

use self::link::Targets;
use crate::changelog_fragment::Fragment;
use crate::changelog_fragment::FragmentError;
use crate::finding::Finding;
use crate::fuzz;
use crate::fuzz::FuzzError;
use crate::fuzz::FuzzWorkspace;
use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::repository::cargo_command;
use crate::verdict::Verdict;
use crate::workspace;
use crate::workspace::Crate;
use crate::workspace::Kind;
use crate::workspace::WorkspaceError;

const FRAGMENT_FOLDER: &str = "changelog.d/";
const FRAGMENT_README: &str = "README.md";

const FORM_FOLDER: &str = ".github/ISSUE_TEMPLATE/";
const FORM_CONFIG: &str = "config.yml";

/// The sets of components that are built and tested on their own (07 §2.4).
const FEATURE_SETS: [&str; 3] = ["full", "headless", "minimal"];

/// The highest layer that has to build for a browser and stay away from the platform.
const TOP_PORTABLE_LAYER: u8 = 2;

/// One check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    LicenceHeaders,
    ChangelogFragments,
    Links,
    IssueForms,
    Architecture,
    FuzzTargets,
    FormatGuard,
    LookLiterals,
    Texts,
    Gallery,
    Format,
    Clippy,
    Rustdoc,
    Tests,
    FeatureSets,
    PdfConformance,
    PortableLayers,
    Dependencies,
}

/// How a check that found nothing ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Completion {
    /// It ran.
    Done,
    /// It could not run here, for this reason.
    Skipped(&'static str),
}

/// Why a check did not pass.
#[derive(Debug, thiserror::Error)]
enum StepError {
    #[error("`cargo` could not run: {0}")]
    Start(#[source] io::Error),
    #[error("the PDF files could not be prepared: {0}")]
    Samples(#[from] io::Error),
    #[error("`cargo {command}` ended with {status}")]
    Command { command: String, status: ExitStatus },
    #[error("{}", list(.0))]
    Findings(Vec<Finding>),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    #[error(transparent)]
    Fuzz(#[from] FuzzError),
    #[error("`docker` could not run: {0}")]
    StartDocker(#[source] io::Error),
    #[error("Docker has to run Linux containers in CI")]
    NoContainers,
    #[error("a PDF does not meet: {0}")]
    Conformance(String),
    #[error("{}", .0.join("\n"))]
    Problems(Vec<String>),
}

/// Runs every check, reports each failure to `out` and goes on after one.
///
/// # Errors
///
/// Returns an error only when `out` cannot be written.
pub(crate) fn run(repository: &Repository, out: &mut impl Write) -> io::Result<Verdict> {
    let mut failed = Vec::new();
    let mut skipped = Vec::new();
    for step in Step::ALL {
        writeln!(out, "== {}", step.name())?;
        match step.run(repository) {
            Ok(Completion::Done) => {}
            Ok(Completion::Skipped(reason)) => {
                writeln!(out, "skipped: {reason}")?;
                skipped.push(step.name());
            }
            Err(error) => {
                writeln!(out, "{error}")?;
                failed.push(step.name());
            }
        }
    }
    if !skipped.is_empty() {
        writeln!(out, "== skipped: {}", skipped.join(", "))?;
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
    const ALL: [Self; 18] = [
        Self::LicenceHeaders,
        Self::ChangelogFragments,
        Self::Links,
        Self::IssueForms,
        Self::Architecture,
        Self::FuzzTargets,
        Self::FormatGuard,
        Self::LookLiterals,
        Self::Texts,
        Self::Gallery,
        Self::Format,
        Self::Clippy,
        Self::Rustdoc,
        Self::Tests,
        Self::FeatureSets,
        Self::PdfConformance,
        Self::PortableLayers,
        Self::Dependencies,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::LicenceHeaders => "licence headers",
            Self::ChangelogFragments => "changelog fragments",
            Self::Links => "links",
            Self::IssueForms => "issue forms",
            Self::Architecture => "architecture",
            Self::FuzzTargets => "fuzz targets",
            Self::FormatGuard => "format guard",
            Self::LookLiterals => "look literals",
            Self::Texts => "texts",
            Self::Gallery => "gallery",
            Self::Format => "format",
            Self::Clippy => "clippy",
            Self::Rustdoc => "rustdoc",
            Self::Tests => "tests",
            Self::FeatureSets => "feature sets",
            Self::PdfConformance => "PDF conformance",
            Self::PortableLayers => "portable layers",
            Self::Dependencies => "cargo-deny",
        }
    }

    fn run(self, repository: &Repository) -> Result<Completion, StepError> {
        match self {
            Self::LicenceHeaders => check_licence_headers(repository),
            Self::ChangelogFragments => check_changelog_fragments(repository),
            Self::Links => check_links(repository),
            Self::IssueForms => check_issue_forms(repository),
            Self::Architecture => check_architecture(repository),
            Self::FuzzTargets => check_fuzz_targets(repository),
            Self::FormatGuard => into_problems(format_guard::check(repository)?),
            Self::LookLiterals => into_result(view_code::check_looks(repository)?),
            Self::Texts => into_result(view_code::check_texts(repository)?),
            Self::Gallery => into_result(view_code::check_gallery(repository)?),
            Self::Format => check_format(repository),
            Self::Clippy => cargo(
                repository,
                "clippy --workspace --all-targets --locked -- -D warnings",
                None,
            ),
            Self::Rustdoc => cargo(
                repository,
                "doc --workspace --no-deps --document-private-items --locked",
                Some(("RUSTDOCFLAGS", OsStr::new("-D warnings"))),
            ),
            Self::Tests => cargo(repository, "test --workspace --locked", None),
            Self::FeatureSets => check_feature_sets(repository),
            Self::PdfConformance => return pdf_conformance::check(repository),
            Self::PortableLayers => build_portable_layers(repository),
            Self::Dependencies => check_dependencies(repository),
        }?;
        Ok(Completion::Done)
    }
}

/// Runs `cargo` with the space-separated `arguments` and shows its output.
fn cargo(
    repository: &Repository,
    arguments: &str,
    variable: Option<(&str, &OsStr)>,
) -> Result<(), StepError> {
    let status = cargo_command(repository)
        .args(arguments.split(' '))
        .envs(variable)
        .status()
        .map_err(StepError::Start)?;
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
    let files = repository.files()?;
    for file in files.iter().filter(|file| has_extension(file, "rs")) {
        findings.extend(licence_header::check(file, &repository.read(file)?));
    }
    into_result(findings)
}

fn has_extension(file: &str, wanted: &str) -> bool {
    let extension = Path::new(file).extension();
    extension.is_some_and(|extension| extension == wanted)
}

/// Checks the links of the Markdown files and of the issue forms, whose texts are Markdown.
fn check_links(repository: &Repository) -> Result<(), StepError> {
    let files = repository.files()?;
    let mut targets = Targets::new(&files);
    let mut texts = Vec::new();
    for file in &files {
        let is_markdown = has_extension(file, "md");
        if !is_markdown && !file.starts_with(FORM_FOLDER) {
            continue;
        }
        let text = repository.read(file)?;
        if is_markdown {
            targets.add_headings(file, &text);
        }
        texts.push((file, text));
    }
    let mut findings = Vec::new();
    for (file, text) in &texts {
        findings.extend(targets.check(file, text));
    }
    into_result(findings)
}

fn check_issue_forms(repository: &Repository) -> Result<(), StepError> {
    let mut findings = Vec::new();
    for file in repository.files()? {
        let Some(name) = file.strip_prefix(FORM_FOLDER) else {
            continue;
        };
        let text = repository.read(&file)?;
        findings.extend(if name == FORM_CONFIG {
            issue_form::check_config(&file, &text)
        } else {
            issue_form::check(&file, &text)
        });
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

fn check_architecture(repository: &Repository) -> Result<(), StepError> {
    let crates = workspace::crates(repository)?;
    let mut problems = architecture::check(&crates);
    let files = repository.files()?;
    for portable in crates.iter().filter(|candidate| is_portable(candidate)) {
        let folder = format!("{}src/", repository.folder_of(&portable.manifest));
        for file in files.iter().filter(|file| file.starts_with(&folder)) {
            let findings = platform_api::check(file, &repository.read(file)?);
            problems.extend(findings.iter().map(Finding::to_string));
        }
    }
    into_problems(problems)
}

fn check_fuzz_targets(repository: &Repository) -> Result<(), StepError> {
    let workspace = FuzzWorkspace::load(repository)?;
    into_problems(workspace.problems(&repository.files()?))
}

fn check_format(repository: &Repository) -> Result<(), StepError> {
    cargo(repository, "fmt --all --check", None)?;
    let fuzz = format!("fmt --manifest-path {} --check", fuzz::MANIFEST);
    cargo(repository, &fuzz, None)
}

/// Checks both workspaces against `deny.toml`; the fuzz workspace adds its own exceptions.
fn check_dependencies(repository: &Repository) -> Result<(), StepError> {
    cargo(repository, "deny --locked check", None)?;
    let fuzz = format!(
        "deny --manifest-path {} --locked --config deny.toml check",
        fuzz::MANIFEST
    );
    cargo(repository, &fuzz, None)
}

/// Whether `candidate` lies in a layer that has to work without a platform.
fn is_portable(candidate: &Crate) -> bool {
    candidate
        .role
        .as_ref()
        .is_ok_and(|role| role.layer <= TOP_PORTABLE_LAYER && !role.is(Kind::Support))
}

fn check_feature_sets(repository: &Repository) -> Result<(), StepError> {
    for set in FEATURE_SETS {
        let features =
            format!("--package spwk-app --no-default-features --features {set} --locked");
        cargo(
            repository,
            &format!("clippy {features} --all-targets -- -D warnings"),
            None,
        )?;
        cargo(repository, &format!("test {features}"), None)?;
    }
    Ok(())
}

fn build_portable_layers(repository: &Repository) -> Result<(), StepError> {
    let crates = workspace::crates(repository)?;
    let mut build = "build --target wasm32-unknown-unknown --locked".to_owned();
    for portable in crates.iter().filter(|candidate| is_portable(candidate)) {
        build.push_str(" --package ");
        build.push_str(&portable.name);
    }
    cargo(repository, &build, None)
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

fn into_problems(problems: Vec<String>) -> Result<(), StepError> {
    if problems.is_empty() {
        Ok(())
    } else {
        Err(StepError::Problems(problems))
    }
}

fn list(findings: &[Finding]) -> String {
    let lines: Vec<String> = findings.iter().map(Finding::to_string).collect();
    lines.join("\n")
}
