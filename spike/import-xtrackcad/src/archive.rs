// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::io::Cursor;
use std::io::Read;

use zip::ZipArchive;

use crate::error::ImportError;
use crate::limits::Limits;

const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
const LAYOUT_SUFFIX: &str = ".xtc";

/// Whether the bytes start like a ZIP archive.
pub(crate) fn is_archive(bytes: &[u8]) -> bool {
    bytes.starts_with(ZIP_MAGIC)
}

/// Decompresses the one layout of an `.xtce` archive.
///
/// The entry is found by its suffix; its name is never used as a file path.
pub(crate) fn layout_bytes(bytes: &[u8], limits: &Limits) -> Result<Vec<u8>, ImportError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    if archive.len() > limits.archive_entries {
        return Err(ImportError::LimitExceeded("archive entries"));
    }
    let mut layouts = Vec::new();
    for name in archive.file_names() {
        let name = name?;
        if name.to_ascii_lowercase().ends_with(LAYOUT_SUFFIX) {
            layouts.push(name.into_owned());
        }
    }
    let [name] = layouts.as_slice() else {
        return Err(ImportError::ArchiveLayouts(layouts.len()));
    };
    let bound = u64::try_from(limits.layout_bytes).unwrap_or(u64::MAX);
    let mut layout = Vec::new();
    archive
        .by_name(name)?
        .take(bound.saturating_add(1))
        .read_to_end(&mut layout)
        .map_err(ImportError::ArchiveEntry)?;
    if layout.len() > limits.layout_bytes {
        return Err(ImportError::LimitExceeded("layout size"));
    }
    Ok(layout)
}
