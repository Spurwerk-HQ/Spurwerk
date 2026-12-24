// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Project format (ADR-0005, `docs/spec/project/`).
//!
//! A file is an archive of stored entries: the manifest first, then one Zstandard frame of JSON per
//! part. This crate works on bytes only.

pub mod api;

mod archive;
mod assembly;
mod attachments;
mod frame;
mod limits;
mod manifest;
mod migration;
mod parts;
mod project_file;
#[cfg(test)]
mod sample;
#[cfg(test)]
mod schema_test;
