// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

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
