// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program without a window.

use std::process::ExitCode;

use spwk_app::api;

fn main() -> ExitCode {
    api::run_headless()
}
