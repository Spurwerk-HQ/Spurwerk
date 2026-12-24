// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::parts::ARTICLES;
pub use crate::parts::ATTACHMENTS;
pub use crate::parts::PROJECT;
pub use crate::parts::TRACK;
pub use crate::project_file::ProjectFile;
#[cfg(any(test, feature = "fuzzing"))]
pub use crate::project_file::file_of;
