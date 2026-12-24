// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The workbench: the main window of Spurwerk and what it shows.

pub mod api;
mod command;
#[cfg(any(target_os = "linux", test))]
mod display;
pub(crate) mod docking;
mod floating_notice;
mod help;
mod key_map;
mod layout_views;
mod menus;
mod object_list;
mod plan_command;
mod preferences;
mod project_desk;
mod project_flow;
mod project_text;
mod reserved_keys;
mod settings_dialog;
mod setup;
mod shortcut_page;
mod shortcut_text;
mod situation;
mod workbench;
mod workspace;
