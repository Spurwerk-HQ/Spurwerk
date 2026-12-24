// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The checks of a Project and the findings they report (R-CHK-1, R-CHK-5).
//!
//! A check is a rule behind the port [`api::CheckRule`]. Rules only read a snapshot, so they run on any
//! thread.

pub mod api;
mod finding;
mod loose_ends;
mod minimum_radius;
mod overlaps;
mod plan_check;
mod report;
mod rule;
mod stranded_track;
