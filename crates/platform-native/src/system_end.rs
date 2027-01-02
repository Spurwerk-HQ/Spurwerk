// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The end of the program that the operating system decides on, such as at a sign-out or a shutdown.

#[cfg(unix)]
mod end_signal;

use std::io;

#[cfg(windows)]
use session_end_guard::SessionEndGuard;

/// Keeps the watch; hold it until the program ends.
#[derive(Debug)]
#[must_use = "the watch may end when it is dropped"]
pub struct SystemEndWatch {
    #[cfg(windows)]
    _guard: SessionEndGuard,
}

/// Calls `on_end` when the operating system ends the program, on a thread of its own.
///
/// On Windows it is called when the session ends, and Windows waits a few seconds for it. On the
/// other systems it is called on `SIGTERM`, `SIGHUP` and `SIGINT`, and the program ends after it.
///
/// # Errors
///
/// Returns the error of the system when it refuses the watch.
#[cfg(windows)]
pub fn watch_system_end(on_end: impl FnOnce() + Send + 'static) -> io::Result<SystemEndWatch> {
    let guard = session_end_guard::watch(on_end)?;
    Ok(SystemEndWatch { _guard: guard })
}

/// Calls `on_end` when the operating system ends the program, on a thread of its own.
///
/// On Windows it is called when the session ends, and Windows waits a few seconds for it. On the
/// other systems it is called on `SIGTERM`, `SIGHUP` and `SIGINT`, and the program ends after it.
///
/// # Errors
///
/// Returns the error of the system when it refuses the watch.
#[cfg(unix)]
pub fn watch_system_end(on_end: impl FnOnce() + Send + 'static) -> io::Result<SystemEndWatch> {
    end_signal::watch(on_end)?;
    Ok(SystemEndWatch {})
}
