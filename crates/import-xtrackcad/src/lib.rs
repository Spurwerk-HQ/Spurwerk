// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the track of XTrackCAD parameter files (`.xtp`) into articles of the Catalogue (R-IO-1).
//!
//! The format is the one that the project's wiki documents and that XTrackCAD 5.3.1 reads: lines
//! that begin with a keyword, lengths in inches, angles in degrees clockwise from north.

pub mod api;

mod decoding;
mod entry;
mod importer;
mod parameter_file;
mod scales;
mod shape;
mod words;

#[cfg(test)]
mod tests;
