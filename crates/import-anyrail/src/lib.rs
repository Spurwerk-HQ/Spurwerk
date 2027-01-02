// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the plans of AnyRail (`.any`) for a new Project and the articles of their track for the
//! Catalogue (R-IO-8b, R-IO-17).
//!
//! A file is a binary archive of objects (`archive`), whose classes `schema` lists. It measures
//! in centimetres from the top left corner, with y downwards; an angle of 0 points up and grows
//! counter-clockwise.

pub mod api;

mod archive;
mod article_importer;
mod articles;
mod budget;
mod byte_reader;
mod drawing;
mod geometry;
mod header;
mod label;
mod layout;
mod layout_importer;
mod outline;
mod part;
mod pen;
mod plan;
mod scale;
mod schema;
mod value;
mod way;
mod way_finder;
mod ways;

#[cfg(test)]
mod archive_tests;
#[cfg(test)]
mod article_tests;
#[cfg(test)]
mod limit_tests;
#[cfg(test)]
mod number_tests;
#[cfg(test)]
mod part_tests;
#[cfg(test)]
mod real_plans;
#[cfg(test)]
mod test_archive;
#[cfg(test)]
mod test_plan;
#[cfg(test)]
mod tests;
