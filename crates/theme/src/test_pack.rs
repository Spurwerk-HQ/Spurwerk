// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic portable profiles.

use crate::pack::Pack;

pub(crate) const MANIFEST: &str = r##"schema = 2
id = "test"
name = "Test"
accent = "#58279C"
[extensions."org.spurwerk.spurwerk"]
version = 1
[extensions."org.spurwerk.spurwerk".data]
mode = "dark"
[extensions."org.spurwerk.spurwerk".data.tokens]
"##;

/// A profile with the specified groups under its product token table.
pub(crate) fn source(manifest: &str, tokens: &str) -> String {
    let groups = tokens.lines().map(|line| {
        if let Some(group) = line.strip_prefix('[') {
            format!("[extensions.\"org.spurwerk.spurwerk\".data.tokens.{group}")
        } else {
            line.to_owned()
        }
    });
    format!("{manifest}{}", groups.collect::<Vec<_>>().join("\n"))
}

/// A theme based on a named profile with the specified tokens.
pub(crate) fn pack(id: &str, base: &str, tokens: &str) -> Pack {
    let manifest = MANIFEST
        .replace("\"test\"", &format!("\"{id}\""))
        .replace("mode =", &format!("base = \"{base}\"\nmode ="));
    Pack::parse(&source(&manifest, tokens)).unwrap()
}
