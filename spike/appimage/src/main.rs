// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for O-25: the AppImage with and without FUSE and as the portable version.
//!
//! Never merged. Finds out how it was started, resolves the data root as ADR-0015 rules 1 and 4
//! describe, creates it, counts the starts that found it and prints every fact as `key=value`;
//! the same lines go to `report.txt` in the data root. Usage: `spwk-spike-appimage
//! [--data-root <path>]`.

mod data_root;
mod launch;
mod mounts;
mod report;
mod system;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use report::Report;

const USAGE: &str = "usage: spwk-spike-appimage [--data-root <path>]";

/// Exit status when the arguments are not understood.
const EXIT_USAGE: u8 = 2;

/// Exit status when no data root can be resolved or created.
const EXIT_DATA_ROOT: u8 = 3;

fn main() -> ExitCode {
    let option = match parse_args(std::env::args_os().skip(1)) {
        Ok(option) => option,
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let mut report = Report::default();
    system::add_to(&mut report);
    let launch = launch::detect();
    launch.add_to(&mut report);

    let resolved = match data_root::resolve(option, launch.program_folder()) {
        Ok(resolved) => resolved,
        Err(error) => {
            report.add("data_root", format_args!("unresolved ({error})"));
            print!("{}", report.text());
            return ExitCode::from(EXIT_DATA_ROOT);
        }
    };
    report.add("data_root_source", resolved.source);
    report.add("data_root", resolved.path.display());

    let status = match data_root::record_start(&resolved.path) {
        Ok(starts) => {
            report.add("starts", starts);
            if let Err(error) = std::fs::write(resolved.path.join("report.txt"), report.text()) {
                report.add("report_written", format_args!("no ({error})"));
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            report.add("starts", format_args!("not recorded ({error})"));
            ExitCode::from(EXIT_DATA_ROOT)
        }
    };
    print!("{}", report.text());
    status
}

/// Reads the only option, `--data-root <path>`.
///
/// # Errors
///
/// Returns a message for an unknown argument or a missing path.
fn parse_args(mut args: impl Iterator<Item = OsString>) -> Result<Option<PathBuf>, String> {
    let mut data_root = None;
    while let Some(arg) = args.next() {
        if arg == "--data-root" {
            let value = args.next().ok_or("--data-root needs a path")?;
            data_root = Some(PathBuf::from(value));
        } else {
            return Err(format!("unknown argument {}", arg.to_string_lossy()));
        }
    }
    Ok(data_root)
}
