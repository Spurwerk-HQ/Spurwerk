// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the programs `spurwerk` and `spurwerk-headless` run.

use std::io;
use std::io::Write;

/// Opens the main window and runs it until the user closes it.
///
/// Must be called on the main thread.
///
/// # Errors
///
/// Returns an error when the platform gives no window or no graphics device.
#[cfg(feature = "desktop")]
pub fn run_desktop() -> anyhow::Result<()> {
    spwk_ui::api::run()?;
    Ok(())
}

/// Runs the program without a window, which so far only names itself.
///
/// # Errors
///
/// Returns an error when the standard output cannot be written.
pub fn run_headless() -> anyhow::Result<()> {
    writeln!(
        io::stdout(),
        "spurwerk-headless {}",
        env!("CARGO_PKG_VERSION")
    )?;
    Ok(())
}
