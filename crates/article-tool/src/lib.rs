// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The tool of the article database (ADR-0054 rules 7 and 11): it computes the geometry of articles
//! from their measures and checks data sets, with the code that the program reads them with.

pub mod api;

mod command_line;
mod data_set_file;
