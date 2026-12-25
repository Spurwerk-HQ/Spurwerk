// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the vehicles in the plans of the control program Rocrail (R-IO-11).

#![warn(missing_docs)]

pub mod api;
mod character_reference;
mod element_reader;
mod plan_part;
mod read_plan;
mod rocrail_importer;
#[cfg(test)]
mod tests;
mod vehicle;
