// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the programs `spurwerk` and `spurwerk-headless` run.

use std::env;
use std::io;
use std::io::Write;
use std::process::ExitCode;

use crate::command_line::CommandLine;
use crate::start;
use crate::start_error;

/// Opens the main window and runs it until the user closes it.
///
/// Must be called on the main thread. A failure is written to the standard error output.
#[cfg(feature = "desktop")]
pub fn run_desktop() -> ExitCode {
    exit_code(desktop())
}

/// Runs the program without a window, which so far only names itself.
///
/// A failure is written to the standard error output.
pub fn run_headless() -> ExitCode {
    exit_code(headless())
}

#[cfg(feature = "desktop")]
fn desktop() -> anyhow::Result<()> {
    let _data_root = start::open_data_root(&CommandLine::parse(env::args_os().skip(1))?)?;
    spwk_ui::api::run()?;
    Ok(())
}

fn headless() -> anyhow::Result<()> {
    let _data_root = start::open_data_root(&CommandLine::parse(env::args_os().skip(1))?)?;
    writeln!(
        io::stdout(),
        "spurwerk-headless {}",
        env!("CARGO_PKG_VERSION")
    )?;
    Ok(())
}

fn exit_code(result: anyhow::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            start_error::tell(&error);
            ExitCode::FAILURE
        }
    }
}
