// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the programs `spurwerk` and `spurwerk-headless` run.

use std::env;
use std::io;
use std::io::Write;
use std::process::ExitCode;

use spwk_data_root::api::KeptData;
use spwk_l10n::api::Arguments;
use spwk_shared_kernel::api::MessageId;
#[cfg(feature = "desktop")]
use spwk_ui::api::Ending;

use crate::command_line::CommandLine;
use crate::command_line::Task;
#[cfg(feature = "desktop")]
use crate::desktop;
use crate::log::event::Event;
use crate::removal;
use crate::removal::Removal;
#[cfg(feature = "desktop")]
use crate::removal_window;
use crate::session;
use crate::session::Session;
use crate::session::Started;
use crate::session::VERSION;
use crate::session::VERSION_NAME;
use crate::start_error;
use crate::start_error::StartError;
#[cfg(all(feature = "desktop", target_os = "linux"))]
use crate::x11_check;

/// Opens the main window and runs it until the user closes it, or does what the command line asks
/// for instead.
///
/// Must be called on the main thread. A failure is written to the standard error output.
#[cfg(feature = "desktop")]
pub fn run_desktop() -> ExitCode {
    #[cfg(target_os = "linux")]
    if let Some(code) = x11_check::answer() {
        return code;
    }
    or_tell(CommandLine::parse(env::args_os().skip(1)).map_err(StartError::Usage)).map_or_else(
        |code| code,
        |options| match options.task {
            Task::Run => run_window(options),
            Task::RemoveData => {
                let removed = kept_data(&options).and_then(removal_window::run);
                or_tell(removed).map_or_else(|code| code, |()| ExitCode::SUCCESS)
            }
            Task::RemoveDataUnattended => remove_unattended(&options),
        },
    )
}

/// Runs the program without a window, which so far only names itself, or does what the command line
/// asks for instead.
///
/// A failure is written to the standard error output.
pub fn run_headless() -> ExitCode {
    let options = CommandLine::parse(env::args_os().skip(1));
    let options = options.and_then(CommandLine::without_window);
    let name = |_: &Session, _| Ok(writeln!(io::stdout(), "spurwerk-headless {VERSION_NAME}")?);
    match or_tell(options.map_err(StartError::Usage)) {
        Ok(options) if options.task == Task::RemoveDataUnattended => remove_unattended(&options),
        Ok(options) => run(options, name).map_or_else(|code| code, |()| ExitCode::SUCCESS),
        Err(code) => code,
    }
}

/// Runs the main window, and then that about the data of the program if the user wants it.
#[cfg(feature = "desktop")]
fn run_window(options: CommandLine) -> ExitCode {
    let data_root = options.data_root.clone();
    let next = run(options, desktop::run).and_then(|ending| match ending {
        Ending::Closed => Ok(()),
        // The data can be deleted only while no program uses it, this one included.
        Ending::RemoveData => or_tell(removal_window::open_in_new_process(data_root.as_deref())),
    });
    next.map_or_else(|code| code, |()| ExitCode::SUCCESS)
}

/// What the program keeps where `options` and the platform say.
fn kept_data(options: &CommandLine) -> anyhow::Result<KeptData> {
    let place = spwk_platform_native::api::locate_data_root(options.data_root.as_deref())
        .map_err(StartError::Locate)?;
    Ok(KeptData::new(&place.folder, VERSION))
}

fn remove_unattended(options: &CommandLine) -> ExitCode {
    let removed = kept_data(options).and_then(|kept| {
        let translator = session::default_translator()?;
        Ok(removal::run(&kept, &translator, start_error::tell))
    });
    match or_tell(removed) {
        Ok(Removal::Complete) => ExitCode::SUCCESS,
        Ok(Removal::Incomplete) => ExitCode::FAILURE,
        Err(code) => code,
    }
}

/// Opens the session that `options` name, runs `program` with it and reports what goes wrong.
fn run<T>(
    options: CommandLine,
    program: impl FnOnce(&Session, Started) -> anyhow::Result<T>,
) -> Result<T, ExitCode> {
    let (session, started) = or_tell(Session::open(options))?;
    match program(&session, started) {
        Ok(result) => {
            session.log.record(Event::info("app", "ended"));
            Ok(result)
        }
        Err(error) => {
            session
                .log
                .record(Event::error("app", "ended with a failure"));
            let id = MessageId::new("start-ended-with-failure");
            let cause = format!("{error:#}");
            let arguments = Arguments::new().text("cause", &cause);
            start_error::tell(&session.translator.text_with(id, &arguments));
            Err(ExitCode::FAILURE)
        }
    }
}

/// Writes a failure to the standard error output.
fn or_tell<T, E: Into<anyhow::Error>>(result: Result<T, E>) -> Result<T, ExitCode> {
    result.map_err(|error| {
        start_error::tell(&failure_text(&error.into()));
        ExitCode::FAILURE
    })
}

fn failure_text(error: &anyhow::Error) -> String {
    let start_error = error.downcast_ref::<StartError>();
    match (start_error, session::default_translator()) {
        (Some(error), Ok(translator)) => start_error::text(error, &translator),
        _ => format!("{error:#}"),
    }
}
