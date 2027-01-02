// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The workbench: the main window of Spurwerk and what it shows.

pub mod api;
mod command;
mod deliberate;
#[cfg(any(target_os = "linux", test))]
mod display;
pub(crate) mod docking;
mod floating_notice;
mod help;
mod key_map;
mod menus;
mod platform_menus;
mod preferences;
mod project_desk;
mod project_flow;
mod project_text;
mod reserved_keys;
mod settings_dialog;
mod setup;
mod shortcut_page;
mod shortcut_text;
mod workbench;
mod workspace;
