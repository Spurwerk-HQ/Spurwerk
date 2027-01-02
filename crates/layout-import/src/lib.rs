// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Makes a Project of a layout that another program planned: finds its pieces in the Catalogue and
//! keeps the shape of the others as free track (R-IO-2, R-IO-17, ADR-0061).

pub mod api;

mod article_fit;
mod derived_ways;
mod layout_import;
mod matcher;
mod piece_group;
mod piece_place;
mod storable;

#[cfg(test)]
mod limit_tests;
#[cfg(test)]
mod reach_tests;
#[cfg(test)]
mod storable_tests;
#[cfg(test)]
mod tests;
