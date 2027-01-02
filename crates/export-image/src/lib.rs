// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes plans as pictures (R-IO-5, ADR-0013 rule 12).
//!
//! The crate draws the page itself, without a graphics card, so that the same document gives the
//! same bytes on every computer.

pub mod api;

mod canvas;
mod glyphs;
mod picture;
mod png_file;
