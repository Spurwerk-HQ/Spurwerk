// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Names of the files of Projects.

use spwk_ports_storage::api::MAX_ENTRY_NAME;
use spwk_ports_storage::api::is_portable;
use spwk_ports_storage::api::is_portable_path;
use spwk_shared_kernel::api::is_plain_line;

/// What the names of Projects end in, behind the full stop.
const PROJECT_ENDING: &str = "spwk";

/// Whether `name` is that of a Project: portable, shown as it is written, not hidden and with the
/// ending of one, so that no system runs or obeys the file.
#[must_use]
pub fn is_project_name(name: &str) -> bool {
    let is_project = |(stem, ending): (&str, &str)| {
        !stem.is_empty() && ending.eq_ignore_ascii_case(PROJECT_ENDING)
    };
    is_portable(name)
        && is_plain_line(name, MAX_ENTRY_NAME)
        && !name.starts_with('.')
        && name.rsplit_once('.').is_some_and(is_project)
}

/// Whether `path` can be that of a file of a part: portable and shown as it is written.
pub(crate) fn is_part_path(path: &str) -> bool {
    is_portable_path(path) && is_plain_line(path, MAX_ENTRY_NAME)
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
