// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The JSON form of an article (ADR-0054 rule 12).
//!
//! A Project embeds articles and a data set of the Catalogue lists them in the same form. Every
//! field that holds a measure names its unit.

pub mod api;

mod article;
mod geometry;
mod invalid;
mod list;
mod measure_value;
mod measures;
mod names;
mod source;
mod tagged;
mod track_system;
mod values;
