// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the track of XTrackCAD parameter files (`.xtp`) into articles of the Catalogue (R-IO-1)
//! and its layouts (`.xtc`, `.xtce`, `.xti`) for a new Project (R-IO-2).
//!
//! The format is the one that the project's wiki and its source repository define, in the versions 1
//! to 13: lines that begin with a keyword, lengths in inches, angles in degrees clockwise from north.

pub mod api;

mod archive;
mod decoding;
mod easement;
mod entry;
mod format_version;
mod importer;
mod layout;
mod layout_importer;
mod parameter_file;
mod scales;
mod segment_kind;
mod shape;
mod title;
mod track_body;
mod words;

#[cfg(test)]
mod drawing_tests;
#[cfg(test)]
mod layout_limit_tests;
#[cfg(test)]
mod layout_tests;
#[cfg(test)]
mod limit_tests;
#[cfg(test)]
mod number_tests;
#[cfg(test)]
mod real_layouts;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod vehicle_tests;
#[cfg(test)]
mod version_tests;
