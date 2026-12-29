// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The workbench: the main window of Spurwerk and what it shows.

mod accessories;
mod address_entry;
pub mod api;
mod command;
mod connection_status;
#[cfg(any(target_os = "linux", test))]
mod display;
pub(crate) mod docking;
mod feedback;
mod file_request;
mod floating_notice;
mod help;
mod key_map;
mod look;
mod menus;
mod message_desk;
mod operation_desk;
mod operation_view;
mod path_dialog;
mod platform_menus;
mod preferences;
mod profile_mode;
mod project_desk;
mod project_flow;
mod project_text;
mod protocol_monitor;
mod quit_flow;
mod record_store;
mod reserved_keys;
mod safety;
mod settings_dialog;
mod setup;
mod shortcut_page;
mod shortcut_text;
mod stop_desk;
mod stop_keys;
mod stop_view;
mod supervision;
mod throttles;
mod workbench;
mod workspace;
