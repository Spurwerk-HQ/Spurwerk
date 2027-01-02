// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a backup holds at most; the writer keeps the limits, the reader enforces them.

use spwk_ports_platform::api::ByteLimit;
use spwk_ports_storage::api::MAX_ARCHIVE_BYTES;

/// The largest file, which is that of a Project.
pub(crate) const FILE_LIMIT: ByteLimit = ByteLimit::new(MAX_ARCHIVE_BYTES as u64);

/// All files together, below the size from which a ZIP archive needs its 64-bit form.
pub(crate) const TOTAL_LIMIT: u64 = 4_000_000_000;

/// The files of all parts together with the Projects.
pub(crate) const MAX_FILES: usize = 10_000;

/// The manifest, with room for the longest names of all files.
pub(crate) const MANIFEST_LIMIT: u64 = 16 << 20;

/// How deep folders lie in one another inside a part.
pub(crate) const MAX_DEPTH: usize = 4;
