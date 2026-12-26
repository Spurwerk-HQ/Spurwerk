// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::archive_rule::MAX_ARCHIVE_BYTES;
pub use crate::archive_rule::MAX_ARCHIVE_ENTRIES;
pub use crate::archive_rule::MAX_ENTRY_NAME;
pub use crate::archive_rule::is_entry_name;
pub use crate::error::ReadError;
pub use crate::error::WriteError;
pub use crate::opened::Access;
pub use crate::opened::Opened;
pub use crate::opened::PartName;
pub use crate::opened::PartProblem;
pub use crate::opened::PartReport;
pub use crate::portable_name::is_portable;
pub use crate::portable_name::is_portable_path;
pub use crate::storage::Storage;
pub use crate::stored_part::StoredPart;
