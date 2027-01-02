// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks whether the program can be an X11 client before it opens its window (ADR-0040 rule 3).
//!
//! winit builds one event loop in a process and ends the process when a library is missing. So a
//! second process of the program builds the loop first, and its exit code is the answer.

use std::env;
use std::ffi::OsStr;
use std::io;
use std::process::Command;
use std::process::ExitCode;
use std::process::Stdio;
use std::thread;
use std::time::Duration;
use std::time::Instant;

/// The only argument of the process that checks.
const OPTION: &str = "--check-x11";

/// How long an X server may take to answer.
const PATIENCE: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(20);

/// Checks and returns the answer, when this process was started for it.
pub(crate) fn answer() -> Option<ExitCode> {
    let mut arguments = env::args_os().skip(1);
    if arguments.next().as_deref() != Some(OsStr::new(OPTION)) {
        return None;
    }
    Some(match spwk_ui::api::try_x11() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    })
}

/// Whether a process of the program can build an event loop for X11.
pub(crate) fn has_x11() -> bool {
    let check = env::current_exe().and_then(|program| {
        let mut command = Command::new(program);
        command.arg(OPTION);
        succeeds(&mut command, PATIENCE)
    });
    check.unwrap_or(false)
}

/// Whether `command` ends within `patience` and succeeds; it is stopped after that.
fn succeeds(command: &mut Command, patience: Duration) -> io::Result<bool> {
    let command = command.stdin(Stdio::null()).stdout(Stdio::null());
    let mut process = command.stderr(Stdio::null()).spawn()?;
    let end = Instant::now() + patience;
    while Instant::now() < end {
        if let Some(status) = process.try_wait()? {
            return Ok(status.success());
        }
        thread::sleep(POLL);
    }
    process.kill()?;
    process.wait()?;
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str, patience: Duration) -> bool {
        let mut command = Command::new("sh");
        succeeds(command.args(["-c", script]), patience).unwrap()
    }

    #[test]
    fn only_a_process_that_succeeds_in_time_counts() {
        // Long enough for a busy computer; the first three end at once.
        let long = Duration::from_secs(60);
        assert!(shell("exit 0", long));
        assert!(!shell("exit 1", long));
        assert!(!shell("kill -9 $$", long));
        assert!(!shell("exec sleep 600", Duration::from_millis(100)));
    }

    #[test]
    fn a_program_that_is_not_there_is_an_error() {
        let result = succeeds(&mut Command::new("/no/such/program"), PATIENCE);
        assert!(result.is_err());
    }
}
