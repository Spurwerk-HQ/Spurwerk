// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lists as files for spreadsheets and other programs (R-IO-7, R-BLD-1).

pub mod api;

mod comparison_csv;
mod csv;
mod listed_csv;
mod parts_csv;
mod parts_json;
mod row;
#[cfg(test)]
mod sample;
#[cfg(test)]
mod specification_test;
