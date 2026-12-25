// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::collection_file::CollectionFile;
#[cfg(any(test, feature = "fuzzing"))]
pub use crate::collection_file::file_of;
pub use crate::collection_file::schema_version;
pub use crate::collection_store::CollectionProblem;
pub use crate::collection_store::CollectionStore;
pub use crate::collection_store::CollectionStoreError;
pub use crate::collection_store::OpenedCollection;
