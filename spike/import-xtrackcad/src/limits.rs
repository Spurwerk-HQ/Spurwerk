// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

/// Bounds for untrusted input.
#[derive(Clone, Debug, PartialEq)]
pub struct Limits {
    /// Size of the layout text, decompressed.
    pub layout_bytes: usize,
    /// Length of one line.
    pub line_bytes: usize,
    /// Number of objects in a layout.
    pub objects: usize,
    /// Number of lines in one object.
    pub lines_per_object: usize,
    /// Number of entries in an archive.
    pub archive_entries: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            layout_bytes: 64 * 1024 * 1024,
            line_bytes: 64 * 1024,
            objects: 500_000,
            lines_per_object: 100_000,
            archive_entries: 1_000,
        }
    }
}
