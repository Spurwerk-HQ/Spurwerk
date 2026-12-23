// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks and maintenance commands of the Spurwerk repository.

mod changelog_fragment;
mod check;
mod finding;
mod markdown;
mod repository;
mod workspace;
mod yaml;

use std::env;
use std::io;
use std::io::Write;
use std::process::ExitCode;

use crate::check::Verdict;
use crate::repository::Repository;

const USAGE: &str = "usage: cargo xtask check";

fn main() -> io::Result<ExitCode> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let mut out = io::stdout();
    if arguments != ["check"] {
        writeln!(out, "{USAGE}")?;
        return Ok(ExitCode::FAILURE);
    }
    match check::run(&Repository::of_this_crate(), &mut out)? {
        Verdict::Passed => Ok(ExitCode::SUCCESS),
        Verdict::Failed => Ok(ExitCode::FAILURE),
    }
}
