// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads the plans of WinTrack (`.tra`) for a new Project (R-IO-8a, ADR-0060, ADR-0062).
//!
//! The format was learnt from plan files alone; `spike/README.md` describes it. Numbers are
//! little-endian, lengths in millimetres, angles in radians counter-clockwise.

pub mod api;

mod byte_reader;
mod heights;
mod joints;
mod learnt_ends;
mod own_drawing;
mod plan;
mod plan_layout;
mod plan_reader;
mod suggestion;
mod wintrack_importer;

#[cfg(test)]
mod limit_tests;
#[cfg(test)]
mod real_plans;
#[cfg(test)]
mod test_plan;
#[cfg(test)]
mod tests;
