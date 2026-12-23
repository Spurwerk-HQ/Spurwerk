// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks and maintenance commands of the Spurwerk repository.

mod changelog_fragment;
mod check;
mod code;
mod contribution;
mod finding;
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
use crate::repository::Repository;
use crate::verdict::Verdict;

const USAGE: &str = "usage: cargo xtask <command>

  check                  run every check of the repository
  contributions <range>  check the DCO sign-off and the CLA signature of every commit in the
                         range, such as origin/main..HEAD";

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

fn run(arguments: &[&str], out: &mut impl Write) -> Result<Verdict, ContributionError> {
    let repository = Repository::of_this_crate();
    match arguments {
        ["check"] => Ok(check::run(&repository, out)?),
        ["contributions", range] => contribution::run(&repository, range, out),
        _ => {
            writeln!(out, "{USAGE}")?;
            Ok(Verdict::Failed)
        }
    }
}
