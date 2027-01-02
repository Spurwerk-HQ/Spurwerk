// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask contributions`: the DCO sign-off and the CLA signature of every commit (O-71).

mod commit;
mod roster;

use std::io;
use std::io::Write;

use self::roster::Roster;
use self::roster::RosterError;
use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::verdict::Verdict;

const ROSTER_FILE: &str = "docs/cla-signatures.md";

/// Why the commits could not be checked.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ContributionError {
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error("{ROSTER_FILE} could not be read: {0}")]
    Roster(#[from] RosterError),
    #[error("the output of `git log` has an unknown form")]
    Log,
    #[error("the result could not be written: {0}")]
    Output(#[from] io::Error),
}

/// Checks every commit of `range`, such as `origin/main..HEAD`, and reports each problem to `out`.
///
/// # Errors
///
/// Returns an error when Git, the roster or `out` fails; a commit with a problem is a verdict.
pub(crate) fn run(
    repository: &Repository,
    range: &str,
    out: &mut impl Write,
) -> Result<Verdict, ContributionError> {
    let roster = Roster::parse(&repository.read(ROSTER_FILE)?)?;
    let log = repository.git(&[
        "log",
        "-z",
        commit::LOG_FORMAT,
        "--end-of-options",
        range,
        "--",
    ])?;
    let commits = commit::parse_all(&log).ok_or(ContributionError::Log)?;
    let mut verdict = Verdict::Passed;
    for commit in &commits {
        for problem in commit.problems(&roster) {
            verdict = Verdict::Failed;
            writeln!(out, "{} \"{}\": {problem}", commit.id, commit.summary)?;
        }
    }
    writeln!(out, "{} commits checked", commits.len())?;
    Ok(verdict)
}
