// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the track of XTrackCAD parameter files (`.xtp`) into articles of the Catalogue (R-IO-1)
//! and its layouts (`.xtc`, `.xtce`) for a new Project (R-IO-2).
//!
//! The format is the one that the project's wiki documents and that XTrackCAD 5.3.1 reads: lines
//! that begin with a keyword, lengths in inches, angles in degrees clockwise from north.

pub mod api;

mod archive;
mod decoding;
mod entry;
mod importer;
mod layout;
mod layout_importer;
mod parameter_file;
mod scales;
mod shape;
mod title;
mod track_body;
mod words;

#[cfg(test)]
mod drawing_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod real_layouts;
#[cfg(test)]
mod tests;
