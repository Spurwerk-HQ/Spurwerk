// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads and writes track plans in the Open Model Railroad Interchange Format, OMRIF 1.0
//! (`.omrif`, R-IO-3), as its published schema describes it.
//!
//! The format counts angles from up, counter-clockwise, and `y` downwards; an endpoint looks away
//! from its part, as here.

pub mod api;

mod file;
mod frame;
mod kept;
mod legs;
mod omrif_exporter;
mod omrif_importer;
mod part_kind;
mod position;
mod read_layout;
mod read_segment;
mod section;
mod way;
mod write_layout;
mod write_part;

#[cfg(test)]
mod export_tests;
#[cfg(test)]
mod import_tests;
#[cfg(test)]
mod limit_tests;
