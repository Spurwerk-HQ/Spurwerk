// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program without a window.

use spwk_app::api;

fn main() -> anyhow::Result<()> {
    api::run_headless()
}
