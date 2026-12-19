// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file system a path lies on, read from `/proc/self/mountinfo`.

use std::fs;
use std::path::{Path, PathBuf};

/// Returns the file-system type of the deepest mount that contains `path`, such as
/// `fuse.Spurwerk-0.0.1-spike-x86_64.AppImage` or `ext4`.
pub fn filesystem_of(path: &Path) -> Option<String> {
    let text = fs::read_to_string("/proc/self/mountinfo").ok()?;
    text.lines()
        .filter_map(parse_line)
        .filter(|(mount_point, _)| path.starts_with(mount_point))
        .max_by_key(|(mount_point, _)| mount_point.as_os_str().len())
        .map(|(_, filesystem)| filesystem)
}

/// Splits one mountinfo line into its mount point (field 5) and the file-system type, the first
/// field after the ` - ` separator (proc(5)).
fn parse_line(line: &str) -> Option<(PathBuf, String)> {
    let (mount_fields, super_fields) = line.split_once(" - ")?;
    let mount_point = mount_fields.split(' ').nth(4)?;
    let filesystem = super_fields.split(' ').next()?;
    Some((PathBuf::from(unescape(mount_point)), filesystem.to_owned()))
}

/// Undoes the octal escapes mountinfo uses for space, tab, line feed and backslash.
fn unescape(field: &str) -> String {
    field
        .replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}
