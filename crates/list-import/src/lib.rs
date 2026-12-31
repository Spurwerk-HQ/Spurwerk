// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tells what the lists of others mean for the articles that the user knows (R-IO-7, R-IO-17).

pub mod api;

mod column;
mod formula;
mod known_articles;
mod parts_import;
mod parts_reading;
mod price_import;
mod price_reading;

#[cfg(test)]
mod test_list;
