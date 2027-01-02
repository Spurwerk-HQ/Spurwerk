// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::data_set::DataSetError;
pub use crate::data_set::SCHEMA_VERSION;
pub use crate::derivation::derive_geometry;
pub use crate::published::PublishedError;
pub use crate::published::is_as_written;
pub use crate::published::read_published;
pub use crate::published::read_published_folder;
pub use crate::published::write_published;
#[cfg(any(test, feature = "fuzzing"))]
pub use crate::round_trip::can_be_planned_with;
#[cfg(any(test, feature = "fuzzing"))]
pub use crate::round_trip::survives_writing;
pub use crate::store::CatalogueError;
pub use crate::store::CatalogueStore;
pub use crate::store::DATA_SET_LIMIT;
pub use crate::store::UnreadSet;
