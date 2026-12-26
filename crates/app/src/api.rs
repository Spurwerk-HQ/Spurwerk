// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the programs `spurwerk` and `spurwerk-headless` run.

use std::env;
use std::io;
use std::io::Write;
use std::process::ExitCode;

use spwk_l10n::api::Arguments;
use spwk_shared_kernel::api::MessageId;

use crate::command_line::CommandLine;
use crate::command_line::UsageError;
#[cfg(feature = "desktop")]
use crate::desktop;
use crate::log::event::Event;
use crate::session;
use crate::session::Session;
use crate::session::Started;
use crate::session::VERSION_NAME;
use crate::start_error;
use crate::start_error::StartError;
#[cfg(all(feature = "desktop", target_os = "linux"))]
use crate::x11_check;

/// Opens the main window and runs it until the user closes it.
///
/// Must be called on the main thread. A failure is written to the standard error output.
#[cfg(feature = "desktop")]
pub fn run_desktop() -> ExitCode {
    #[cfg(target_os = "linux")]
    if let Some(code) = x11_check::answer() {
        return code;
    }
    run(Ok, desktop::run)
}

/// Runs the program without a window, which so far only names itself.
///
/// A failure is written to the standard error output.
pub fn run_headless() -> ExitCode {
    run(CommandLine::without_project, |_, _| {
        Ok(writeln!(io::stdout(), "spurwerk-headless {VERSION_NAME}")?)
    })
}

/// Opens the session with the options that `check` accepts, runs `program` with it and reports
/// what goes wrong.
fn run(
    check: impl FnOnce(CommandLine) -> Result<CommandLine, UsageError>,
    program: impl FnOnce(&Session, Started) -> anyhow::Result<()>,
) -> ExitCode {
    let (session, started) = match open_session(check) {
        Ok(opened) => opened,
        Err(error) => {
            start_error::tell(&failure_text(&error));
            return ExitCode::FAILURE;
        }
    };
    match program(&session, started) {
        Ok(()) => {
            session.log.record(Event::info("app", "ended"));
            ExitCode::SUCCESS
        }
        Err(error) => {
            session
                .log
                .record(Event::error("app", "ended with a failure"));
            let id = MessageId::new("start-ended-with-failure");
            let cause = format!("{error:#}");
            let arguments = Arguments::new().text("cause", &cause);
            start_error::tell(&session.translator.text_with(id, &arguments));
            ExitCode::FAILURE
        }
    }
}

fn open_session(
    check: impl FnOnce(CommandLine) -> Result<CommandLine, UsageError>,
) -> anyhow::Result<(Session, Started)> {
    let options = CommandLine::parse(env::args_os().skip(1)).and_then(check);
    Session::open(options.map_err(StartError::Usage)?)
}

fn failure_text(error: &anyhow::Error) -> String {
    let start_error = error.downcast_ref::<StartError>();
    match (start_error, session::default_translator()) {
        (Some(error), Ok(translator)) => start_error::text(error, &translator),
        _ => format!("{error:#}"),
    }
}
