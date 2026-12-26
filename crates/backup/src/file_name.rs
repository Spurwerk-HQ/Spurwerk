// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Names of files that mean the same on every platform.

use spwk_ports_storage::api::is_entry_name;

/// What the names of Projects end in, behind the full stop.
const PROJECT_ENDING: &str = "spwk";

/// Letters that Windows allows in no name, apart from those that no archive may have.
const FORBIDDEN: [char; 6] = ['*', '?', '"', '<', '>', '|'];

/// Names that Windows keeps for devices, whatever their extension.
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];

/// Devices whose name ends in a digit.
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];

/// Whether a file called `name`, without a folder, can be made on every platform.
pub(crate) fn is_portable(name: &str) -> bool {
    is_entry_name(name)
        && !name.contains('/')
        && !name.contains(FORBIDDEN)
        && !name.ends_with([' ', '.'])
        && !is_device(name)
}

/// The same for a path with `/` between its folders and the file.
pub(crate) fn is_portable_path(path: &str) -> bool {
    is_entry_name(path) && path.split('/').all(is_portable)
}

/// Whether `name` is that of a Project: portable, not hidden and with the ending of one, so that no
/// system runs or obeys the file.
#[must_use]
pub fn is_project_name(name: &str) -> bool {
    let is_project = |(stem, ending): (&str, &str)| {
        !stem.is_empty() && ending.eq_ignore_ascii_case(PROJECT_ENDING)
    };
    is_portable(name) && !name.starts_with('.') && name.rsplit_once('.').is_some_and(is_project)
}

/// `name`, or the name with the first number behind it that is not taken.
pub(crate) fn free(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    if !is_taken(name) {
        return name.to_owned();
    }
    let (stem, ending) = name.rfind('.').map_or((name, ""), |dot| name.split_at(dot));
    let mut numbered = (2_u32..).map(|number| format!("{stem} {number}{ending}"));
    let free = numbered.find(|name| !is_taken(name));
    free.unwrap_or_else(|| name.to_owned())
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
        assert!(is_portable_path("night/theme.toml"));
        for path in [
            "night/../theme.toml",
            "/theme.toml",
            "night/",
            "aux/theme.toml",
        ] {
            assert!(!is_portable_path(path), "{path}");
        }
    }
}
