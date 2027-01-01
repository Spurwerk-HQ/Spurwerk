// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The articles that a layout is planned with.
//!
//! An article names its manufacturer's numbers, its measures and its geometry, and where it comes
//! from (ADR-0054). This crate holds the model only; reading and writing it is the task of others.

pub mod api;

mod article;
mod catalogue;
mod catalogue_editor;
mod computed_geometry;
mod data_set;
mod gauge;
mod ids;
mod measure_list;
mod measures;
mod measures_check;
mod mirror_image;
mod names;
mod nmra_track;
mod nominal_size;
mod origin;
mod published_set;
mod sha1;
mod source;
mod standard;
#[cfg(test)]
mod test_measures;
mod track_geometry;
mod track_system;
mod uuid;
mod value;
