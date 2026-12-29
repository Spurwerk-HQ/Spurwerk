// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Names of files that mean the same on every platform.

pub(crate) use spwk_ports_storage::api::is_portable;
pub(crate) use spwk_ports_storage::api::is_portable_path;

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
