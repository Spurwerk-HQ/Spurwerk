// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The prices of the user in the data root (R-BLD-1).

pub mod api;

mod price_file;
#[cfg(any(test, feature = "fuzzing"))]
mod round_trip;
mod store;
