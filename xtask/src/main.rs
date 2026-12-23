// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks and maintenance commands of the Spurwerk repository.

mod changelog_fragment;
mod check;
mod code;
mod contribution;
mod finding;
mod fuzz;
mod markdown;
mod repository;
mod verdict;
mod workspace;
mod yaml;

use std::env;
use std::io;
use std::io::Write;
use std::process::ExitCode;

use crate::contribution::ContributionError;
use crate::fuzz::FuzzError;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// Why a command could not do its work.
#[derive(Debug, thiserror::Error)]
enum CommandError {
    #[error(transparent)]
    Contribution(#[from] ContributionError),
    #[error(transparent)]
    Fuzz(#[from] FuzzError),
    #[error("the result could not be written: {0}")]
    Output(#[from] io::Error),
}

const USAGE: &str = "usage: cargo xtask <command>

  check                  run every check of the repository
  contributions <range>  check the DCO sign-off and the CLA signature of every commit in the
                         range, such as origin/main..HEAD
  fuzz list [range]      name the fuzz targets, or those that the commits of the range, such as
                         origin/main...HEAD, can break
  fuzz run <target> <seconds>
                         run a fuzz target; needs Linux on x86-64 and cargo-fuzz";

fn main() -> io::Result<ExitCode> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match run(&arguments, &mut io::stdout()) {
        Ok(Verdict::Passed) => Ok(ExitCode::SUCCESS),
        Ok(Verdict::Failed) => Ok(ExitCode::FAILURE),
        Err(error) => {
            writeln!(io::stderr(), "{error}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

fn run(arguments: &[&str], out: &mut impl Write) -> Result<Verdict, CommandError> {
    let repository = Repository::of_this_crate();
    match arguments {
        ["check"] => Ok(check::run(&repository, out)?),
        ["contributions", range] => Ok(contribution::run(&repository, range, out)?),
        ["fuzz", "list"] => Ok(fuzz::list(&repository, None, out)?),
        ["fuzz", "list", range] => Ok(fuzz::list(&repository, Some(range), out)?),
        ["fuzz", "run", target, seconds] => Ok(fuzz::run(&repository, target, seconds)?),
        _ => {
            writeln!(out, "{USAGE}")?;
            Ok(Verdict::Failed)
        }
    }
}
