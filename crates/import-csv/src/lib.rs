// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads lists that spreadsheets and shops write as CSV (R-IO-7).
//!
//! The format is that of RFC 4180 with what such programs do differently: semicolons or tabs
//! between the fields, other line ends, the line `sep=` of Excel, and texts in Windows-1252.

pub mod api;

mod csv_importer;
mod file_text;
mod records;
mod separator;
