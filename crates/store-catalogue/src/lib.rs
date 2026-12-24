// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The data sets of the Catalogue in the data root (ADR-0054, `docs/spec/catalogue/`).
//!
//! Every import is a file of its own that stays as it was read until the user removes it.

pub mod api;

mod data_set;
mod derivation;
mod import;
mod import_file;
mod published;
#[cfg(any(test, feature = "fuzzing"))]
mod round_trip;
mod store;

#[cfg(test)]
mod sample;
#[cfg(test)]
mod schema_test;
