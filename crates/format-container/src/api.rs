// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::archive::Entry;
pub use crate::archive::read as read_archive;
pub use crate::archive::write as write_archive;
pub use crate::bounded_list::bounded_list;
pub use crate::container::Container;
pub use crate::container::OpenedContainer;
pub use crate::container::PartKind;
#[cfg(any(test, feature = "fuzzing"))]
pub use crate::container::file_of;
pub use crate::frame::FrameError;
pub use crate::frame::compress;
pub use crate::frame::decompress;
pub use crate::limits::ALL_PARTS as LARGEST_PARTS;
pub use crate::limits::FILE as LARGEST_FILE;
pub use crate::manifest::Age;
pub use crate::manifest::Manifest;
pub use crate::manifest::NAME as MANIFEST_NAME;
pub use crate::manifest::Owner;
pub use crate::manifest::Part;
pub use crate::migration::History;
pub use crate::migration::Migration;
pub use crate::migration::MigrationFailed;
pub use crate::part_contents::PartContents;
