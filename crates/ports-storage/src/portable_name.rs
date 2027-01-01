// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Portable file and folder names for packs and archives.

/// The longest name of an entry in bytes.
const MAX_ENTRY_NAME: usize = 255;

/// Whether `name` is relative, stays in its archive and means the same on every platform.
#[must_use]
fn is_entry_name(name: &str) -> bool {
    let is_forbidden = |letter: char| letter.is_control() || matches!(letter, '\\' | ':');
    name.len() <= MAX_ENTRY_NAME
        && !name.contains(is_forbidden)
        && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

/// Letters that Windows allows in no name, apart from those that no archive may have.
const FORBIDDEN: [char; 6] = ['*', '?', '"', '<', '>', '|'];

/// Names that Windows keeps for devices, whatever their extension.
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];

/// Devices whose name ends in a digit.
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];

/// Whether a file or folder called `name`, without the folder around it, can be made on every
/// platform.
#[must_use]
pub fn is_portable(name: &str) -> bool {
    is_entry_name(name)
        && !name.contains('/')
        && !name.contains(FORBIDDEN)
        && !name.ends_with([' ', '.'])
        && !is_device(name)
}

/// The same for a path with `/` between its folders and the file.
#[must_use]
pub fn is_portable_path(path: &str) -> bool {
    is_entry_name(path) && path.split('/').all(is_portable)
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    let stem = stem.trim_end().to_lowercase();
    let has_digit = |device: &str| {
        let digit = stem.strip_prefix(device).map(|rest| rest.chars());
        let digit = digit.and_then(|mut rest| rest.next().filter(|_| rest.next().is_none()));
        digit.is_some_and(|digit| matches!(digit, '0'..='9' | '¹' | '²' | '³'))
    };
    DEVICES.contains(&stem.as_str()) || NUMBERED_DEVICES.into_iter().any(has_digit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_has_to_work_on_every_platform() {
        for name in [
            "settings.toml",
            "Übersicht 2.spwk",
            "console",
            "com10",
            "a.con",
        ] {
            assert!(is_portable(name), "{name}");
        }
        for name in [
            "",
            ".",
            "..",
            "a/b",
            "a\\b",
            "C:",
            "a?",
            "a.",
            "a ",
            "CON",
            "nul.txt",
            "Com1.toml",
            "lpt²",
            "a\nb",
        ] {
            assert!(!is_portable(name), "{name}");
        }
        assert!(is_portable_path("night/profile.theme.toml"));
        for path in [
            "night/../profile.theme.toml",
            "/profile.theme.toml",
            "night/",
            "aux/profile.theme.toml",
        ] {
            assert!(!is_portable_path(path), "{path}");
        }
    }
}
