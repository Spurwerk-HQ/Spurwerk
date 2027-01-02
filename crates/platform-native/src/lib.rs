// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The platform services on Windows, macOS and Linux.

pub mod api;
#[cfg(any(not(windows), test))]
mod block_on;
mod data_root_place;
mod default_folder;
mod document_folder;
mod file_dialogs;
mod file_offer;
mod file_opener;
mod file_service;
mod guide_place;
mod look;
#[cfg(target_os = "macos")]
mod menu_bar;
#[cfg(any(target_os = "macos", test))]
mod menu_shape;
mod system_end;
