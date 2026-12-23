// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The desktop application.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use spwk_app::api;

fn main() -> anyhow::Result<()> {
    api::run_desktop()
}
