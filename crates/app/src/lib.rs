// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Spurwerk programs and the composition of their components (07 §2.3).

pub mod api;
#[cfg(feature = "desktop")]
mod arrangement_map;
#[cfg(feature = "desktop")]
mod backup_keeper;
#[cfg(feature = "desktop")]
mod backup_work;
#[cfg(feature = "desktop")]
mod catalogue_keeper;
#[cfg(feature = "desktop")]
mod collection_keeper;
mod command_line;
#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod disk_places;
#[cfg(feature = "desktop")]
mod exporters;
#[cfg(feature = "desktop")]
mod file_chooser_thread;
#[cfg(feature = "desktop")]
mod file_job;
#[cfg(feature = "desktop")]
mod file_jobs;
#[cfg(feature = "desktop")]
mod file_problem;
#[cfg(feature = "desktop")]
mod importers;
#[cfg(feature = "desktop")]
mod kept_packs;
#[cfg(feature = "desktop")]
mod language_fonts;
#[cfg(feature = "desktop")]
mod list_importers;
mod log;
#[cfg(feature = "desktop")]
mod model;
#[cfg(feature = "desktop")]
mod model_thread;
#[cfg(feature = "desktop")]
mod pack_keeper;
#[cfg(feature = "desktop")]
mod pack_work;
#[cfg(feature = "desktop")]
mod plan_checker;
#[cfg(feature = "desktop")]
mod platform_looks;
#[cfg(feature = "desktop")]
mod preference_map;
#[cfg(feature = "desktop")]
mod price_keeper;
#[cfg(feature = "desktop")]
mod project_files;
mod removal;
#[cfg(feature = "desktop")]
mod removal_keeper;
#[cfg(feature = "desktop")]
mod removal_window;
mod session;
#[cfg(feature = "desktop")]
mod settings_writer;
mod start_error;
#[cfg(feature = "desktop")]
mod system_browser;
mod user_packs;
mod utc_time;
#[cfg(feature = "desktop")]
mod vehicle_importers;
#[cfg(feature = "desktop")]
mod version_keeper;
#[cfg(feature = "desktop")]
mod workspaces;
#[cfg(all(feature = "desktop", target_os = "linux"))]
mod x11_check;
