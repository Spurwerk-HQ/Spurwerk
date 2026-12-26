// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The folder that holds everything the program writes for a user (04 §8.1, ADR-0015).

pub mod api;
mod data_root;
mod error;
mod layout;
mod lock;
mod override_list;
mod pack_folder;
mod program_version;
mod removal;
mod toml_file;
