// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What holds for every ZIP archive that the program reads (ADR-0005 rule 5).

/// The largest archive in bytes, which leaves room for many times the largest layout planned for.
pub const MAX_ARCHIVE_BYTES: usize = 256 << 20;

/// The most entries of an archive.
pub const MAX_ARCHIVE_ENTRIES: usize = 1024;

/// The longest name of an entry in bytes.
pub const MAX_ENTRY_NAME: usize = 255;

/// Whether `name` is relative, stays in its archive and means the same on every platform.
#[must_use]
pub fn is_entry_name(name: &str) -> bool {
    let is_forbidden = |letter: char| letter.is_control() || matches!(letter, '\\' | ':');
    name.len() <= MAX_ENTRY_NAME
        && !name.contains(is_forbidden)
        && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_stays_in_its_archive() {
        for name in ["a", "a/b.json", "Übersicht.toml", "..a"] {
            assert!(is_entry_name(name), "{name}");
        }
        let long = "x".repeat(MAX_ENTRY_NAME + 1);
        for name in [
            "", "/a", "a/", "a//b", ".", "a/../b", "C:", "a\\b", "a\nb", &long,
        ] {
            assert!(!is_entry_name(name), "{name}");
        }
    }
}
