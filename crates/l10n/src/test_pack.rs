// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small language packs for tests.

use crate::pack::CatalogueFile;
use crate::pack::Pack;
use crate::pack::PackSource;

/// A pack that writes numbers as English does.
pub(crate) fn pack(tag: &str, fallback: &[&str], catalogue: &str) -> Pack {
    pack_with(tag, fallback, [".", ","], catalogue)
}

/// A pack with the given decimal and group separators.
pub(crate) fn pack_with(
    tag: &str,
    fallback: &[&str],
    separators: [&str; 2],
    catalogue: &str,
) -> Pack {
    let source = PackSource {
        manifest: &manifest_with(tag, fallback, separators),
        catalogue: &[CatalogueFile {
            name: "a.ftl",
            text: catalogue,
        }],
    };
    Pack::parse(&source).unwrap()
}

/// The manifest of a pack that writes numbers as English does.
pub(crate) fn manifest(tag: &str, fallback: &[&str]) -> String {
    manifest_with(tag, fallback, [".", ","])
}

fn manifest_with(tag: &str, fallback: &[&str], separators: [&str; 2]) -> String {
    let [decimal, group] = separators;
    format!(
        "tag = \"{tag}\"\nnative-name = \"n\"\nenglish-name = \"e\"\nversion = \"1.0.0\"\n\
         licence = \"MIT\"\nfallback = {fallback:?}\n[formats]\n\
         decimal-separator = \"{decimal}\"\ngroup-separator = \"{group}\"\n\
         date = \"dd{decimal}MM{decimal}yyyy\"\n"
    )
}
