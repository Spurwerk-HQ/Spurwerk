// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::price_file::SCHEMA_VERSION;
#[cfg(any(test, feature = "fuzzing"))]
pub use crate::round_trip::survives_writing;
pub use crate::store::PriceProblem;
pub use crate::store::PriceStore;
pub use crate::store::PriceStoreError;
