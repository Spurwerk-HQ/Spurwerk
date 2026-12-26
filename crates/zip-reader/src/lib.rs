// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! ZIP archives that anyone could have made, opened within limits (R-SEC-2).
//!
//! An archive states the number and the sizes of its files itself. This crate counts them instead of
//! trusting it, and refuses what different programs would read differently.

pub mod api;

mod archive;
mod directory_end;
mod zip_problem;
