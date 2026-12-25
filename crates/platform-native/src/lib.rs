// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The platform services on Windows, macOS and Linux.

pub mod api;
mod data_root_place;
mod default_folder;
mod document_folder;
mod file_service;
mod font_folders;
mod installation;
mod look;
#[cfg(target_os = "macos")]
mod menu_bar;
#[cfg(any(target_os = "macos", test))]
mod menu_shape;
mod opener;
