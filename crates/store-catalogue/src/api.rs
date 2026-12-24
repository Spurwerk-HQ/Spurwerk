// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

#[cfg(any(test, feature = "fuzzing"))]
pub use crate::round_trip::survives_writing;
pub use crate::store::CatalogueError;
pub use crate::store::CatalogueStore;
pub use crate::store::UnreadSet;
