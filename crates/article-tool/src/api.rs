// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

use std::env;
use std::io;
use std::io::Write;
use std::process::ExitCode;

use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::quoted;

use crate::command_line;
use crate::command_line::USAGE;
use crate::data_set_file::work;

/// The most characters of a problem, whose text may come from the file.
const LONGEST_LINE: usize = 2_000;

/// The exit code for arguments that give no task.
const MISUSED: u8 = 2;

/// Does what the arguments of the process say and tells every problem on the standard error, one
/// per line after the name of its file.
pub fn run() -> ExitCode {
    let mut errors = io::stderr().lock();
    let Some((task, files)) = command_line::parse(env::args_os().skip(1)) else {
        return match writeln!(errors, "{USAGE}") {
            Ok(()) | Err(_) => ExitCode::from(MISUSED),
        };
    };
    let mut code = ExitCode::SUCCESS;
    for file in files.into_iter().map(FileLocation::new) {
        for problem in work(task, &file) {
            code = ExitCode::FAILURE;
            let line = format!("{}: {problem}", file.as_path().display());
            if writeln!(errors, "{}", quoted(&line, LONGEST_LINE)).is_err() {
                return code;
            }
        }
    }
    code
}
