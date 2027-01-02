// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The Collection in the data root (ADR-0023, `docs/spec/collection/`).

pub mod api;

mod collection_file;
mod collection_store;
mod manifest;
#[cfg(test)]
mod sample;
#[cfg(test)]
mod schema_test;
mod vehicles_part;
