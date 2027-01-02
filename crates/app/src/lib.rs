// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Spurwerk programs and the composition of their components (07 §2.3).

pub mod api;
#[cfg(feature = "desktop")]
mod arrangement_map;
mod command_line;
#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod disk_places;
#[cfg(test)]
#[cfg(feature = "desktop")]
mod fault_injection;
#[cfg(feature = "desktop")]
mod file_chooser_thread;
#[cfg(feature = "desktop")]
mod guide_opener;
#[cfg(feature = "desktop")]
mod latest_value;
mod log;
#[cfg(feature = "desktop")]
mod message_inbox;
#[cfg(feature = "desktop")]
mod model;
#[cfg(feature = "desktop")]
mod model_thread;
#[cfg(feature = "desktop")]
mod operation;
#[cfg(feature = "desktop")]
mod platform_looks;
#[cfg(feature = "desktop")]
mod preference_map;
#[cfg(feature = "desktop")]
mod project_files;
#[cfg(feature = "desktop")]
mod record_csv;
#[cfg(feature = "desktop")]
mod record_writer;
#[cfg(feature = "desktop")]
mod runtime_thread;
mod session;
#[cfg(feature = "desktop")]
mod session_end;
#[cfg(feature = "desktop")]
mod settings_writer;
mod start_error;
#[cfg(feature = "desktop")]
mod stop_path;
#[cfg(feature = "desktop")]
mod system_clock;
mod user_packs;
#[cfg(feature = "desktop")]
mod window_supervision;
#[cfg(feature = "desktop")]
mod workspaces;
#[cfg(all(feature = "desktop", target_os = "linux"))]
mod x11_check;
