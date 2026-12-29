// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port through which the program stores what belongs in one file (07 §3.1).

pub mod api;

mod archive_rule;
mod error;
mod opened;
mod portable_name;
mod storage;
mod stored_part;
