// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::error::BackupError;
pub use crate::file_name::is_project_name;
pub use crate::progress::Progress;
pub use crate::project_restore::Existing;
pub use crate::project_restore::restore_projects;
pub use crate::project_restore::taken_names;
pub use crate::reader::Backup;
pub use crate::reader::BackupFile;
pub use crate::reader::KnownPart;
pub use crate::reader::PartSummary;
pub use crate::reader::ProjectSummary;
#[cfg(any(test, feature = "fuzzing"))]
pub use crate::untrusted::is_safe;
pub use crate::writer::BackupPlan;
pub use crate::writer::write;
