// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small theme packs for tests.

use crate::pack::Pack;
use crate::pack::PackSource;
use crate::token_file::TokenFile;

pub(crate) const MANIFEST: &str = "schema = 1\nid = \"test\"\nversion = \"1.0.0\"\n\
    mode = \"dark\"\nauthor = \"Someone\"\nlicence = \"MIT\"\n[name]\nen-GB = \"Test\"\n";

/// A theme based on `base` that sets what `tokens` says.
pub(crate) fn pack(id: &str, base: &str, tokens: &str) -> Pack {
    let head = format!("id = \"{id}\"\nbase = \"{base}\"");
    let source = PackSource {
        manifest: &MANIFEST.replace("id = \"test\"", &head),
        token_files: &[TokenFile {
            name: "a.toml",
            text: tokens,
        }],
    };
    Pack::parse(&source).unwrap()
}
