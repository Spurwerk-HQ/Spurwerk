// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The container that the Project and the Collection share (ADR-0005, ADR-0023 rule 1).
//!
//! A file is an archive of stored entries: the manifest first, then one Zstandard frame of JSON per
//! part. This crate works on bytes only and knows no scope.

pub mod api;

mod archive;
mod bounded_list;
mod container;
mod frame;
mod limits;
mod manifest;
mod migration;
mod part_contents;
