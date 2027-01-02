// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The earlier versions of Projects that autosave keeps in the data root (04 §6).
//!
//! Each Project has a ring: a folder with a few versions, of which the oldest gives way to the
//! newest. A version is a whole file in the format of what it keeps, which this crate does not read.

pub mod api;
mod error;
mod ring;
mod ring_file;
mod store;
mod version;
