// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Backups of the data root and of Projects (R-NF-17, ADR-0015 rule 7).
//!
//! A backup is a ZIP archive with a manifest. The parts come through the storage port, so this
//! crate knows no store.

pub mod api;
mod error;
mod file_name;
mod limits;
mod manifest;
mod part_files;
mod progress;
mod project_restore;
mod reader;
#[cfg(any(test, feature = "fuzzing"))]
mod untrusted;
mod writer;
