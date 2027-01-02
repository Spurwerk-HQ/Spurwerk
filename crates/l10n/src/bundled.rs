// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The language packs that ship with the program.

use crate::error::LanguageError;
use crate::pack::CatalogueFile;
use crate::pack::Pack;
use crate::pack::PackSource;

/// The tag of the language in which every text exists.
pub const SOURCE_LANGUAGE: &str = "en-GB";

const SOURCES: [PackSource<'static>; 2] = [
    PackSource {
        manifest: include_str!("../languages/en-GB/language.toml"),
        catalogue: &[
            CatalogueFile {
                name: "attachments.ftl",
                text: include_str!("../languages/en-GB/attachments.ftl"),
            },
            CatalogueFile {
                name: "build.ftl",
                text: include_str!("../languages/en-GB/build.ftl"),
            },
            CatalogueFile {
                name: "catalogue.ftl",
                text: include_str!("../languages/en-GB/catalogue.ftl"),
            },
            CatalogueFile {
                name: "collection.ftl",
                text: include_str!("../languages/en-GB/collection.ftl"),
            },
            CatalogueFile {
                name: "components.ftl",
                text: include_str!("../languages/en-GB/components.ftl"),
            },
            CatalogueFile {
                name: "export.ftl",
                text: include_str!("../languages/en-GB/export.ftl"),
            },
            CatalogueFile {
                name: "layout.ftl",
                text: include_str!("../languages/en-GB/layout.ftl"),
            },
            CatalogueFile {
                name: "plan.ftl",
                text: include_str!("../languages/en-GB/plan.ftl"),
            },
            CatalogueFile {
                name: "prices.ftl",
                text: include_str!("../languages/en-GB/prices.ftl"),
            },
            CatalogueFile {
                name: "print.ftl",
                text: include_str!("../languages/en-GB/print.ftl"),
            },
            CatalogueFile {
                name: "project.ftl",
                text: include_str!("../languages/en-GB/project.ftl"),
            },
            CatalogueFile {
                name: "settings.ftl",
                text: include_str!("../languages/en-GB/settings.ftl"),
            },
            CatalogueFile {
                name: "shortcuts.ftl",
                text: include_str!("../languages/en-GB/shortcuts.ftl"),
            },
            CatalogueFile {
                name: "start.ftl",
                text: include_str!("../languages/en-GB/start.ftl"),
            },
            CatalogueFile {
                name: "workbench.ftl",
                text: include_str!("../languages/en-GB/workbench.ftl"),
            },
        ],
    },
    PackSource {
        manifest: include_str!("../languages/de-DE/language.toml"),
        catalogue: &[
            CatalogueFile {
                name: "attachments.ftl",
                text: include_str!("../languages/de-DE/attachments.ftl"),
            },
            CatalogueFile {
                name: "build.ftl",
                text: include_str!("../languages/de-DE/build.ftl"),
            },
            CatalogueFile {
                name: "catalogue.ftl",
                text: include_str!("../languages/de-DE/catalogue.ftl"),
            },
            CatalogueFile {
                name: "collection.ftl",
                text: include_str!("../languages/de-DE/collection.ftl"),
            },
            CatalogueFile {
                name: "components.ftl",
                text: include_str!("../languages/de-DE/components.ftl"),
            },
            CatalogueFile {
                name: "export.ftl",
                text: include_str!("../languages/de-DE/export.ftl"),
            },
            CatalogueFile {
                name: "layout.ftl",
                text: include_str!("../languages/de-DE/layout.ftl"),
            },
            CatalogueFile {
                name: "plan.ftl",
                text: include_str!("../languages/de-DE/plan.ftl"),
            },
            CatalogueFile {
                name: "prices.ftl",
                text: include_str!("../languages/de-DE/prices.ftl"),
            },
            CatalogueFile {
                name: "print.ftl",
                text: include_str!("../languages/de-DE/print.ftl"),
            },
            CatalogueFile {
                name: "project.ftl",
                text: include_str!("../languages/de-DE/project.ftl"),
            },
            CatalogueFile {
                name: "settings.ftl",
                text: include_str!("../languages/de-DE/settings.ftl"),
            },
            CatalogueFile {
                name: "shortcuts.ftl",
                text: include_str!("../languages/de-DE/shortcuts.ftl"),
            },
            CatalogueFile {
                name: "start.ftl",
                text: include_str!("../languages/de-DE/start.ftl"),
            },
            CatalogueFile {
                name: "workbench.ftl",
                text: include_str!("../languages/de-DE/workbench.ftl"),
            },
        ],
    },
];

/// Reads the packs that ship with the program: English and German.
///
/// # Errors
///
/// Returns [`LanguageError`] when a bundled file is wrong, which the tests of this crate rule out.
pub(crate) fn packs() -> Result<Vec<Pack>, LanguageError> {
    SOURCES.iter().map(Pack::parse).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;

    use super::*;
    use crate::expansion;
    use crate::limit::MAX_EXPANDED_BYTES;
    use crate::outline;

    /// The names of the variables of each message, by message ID.
    fn variables(source: &PackSource<'static>) -> BTreeMap<&'static str, BTreeSet<&'static str>> {
        let mut variables = BTreeMap::<_, BTreeSet<_>>::new();
        let mut message = "";
        for line in source.catalogue.iter().flat_map(|file| file.text.lines()) {
            if line.starts_with('#') {
                continue;
            }
            if let Some((id, _)) = line.split_once(' ')
                && line.starts_with(|c: char| c.is_ascii_alphabetic())
            {
                message = id;
            }
            let names = variables.entry(message).or_default();
            for rest in line.split('$').skip(1) {
                let is_end = |c: char| !c.is_ascii_alphanumeric() && c != '-';
                names.extend(rest.split(is_end).next());
            }
        }
        variables
    }

    #[test]
    fn every_pack_can_be_read() {
        let packs = packs().unwrap();
        let tags: Vec<_> = packs
            .iter()
            .map(|pack| pack.manifest().tag.as_str())
            .collect();
        assert_eq!(tags, ["en-GB", "de-DE"]);
    }

    #[test]
    fn no_message_comes_near_the_largest_size() {
        for source in SOURCES {
            let files = source.catalogue.iter();
            let patterns: Vec<_> = files
                .flat_map(|file| outline::read(file.text).unwrap())
                .collect();
            let sizes = expansion::sizes(&patterns).into_iter();
            let largest = sizes.map(Option::unwrap).max().unwrap();
            assert!(largest <= MAX_EXPANDED_BYTES / 4, "{largest}");
        }
    }

    #[test]
    fn every_message_has_the_same_variables_in_both_languages() {
        let [english, german] = &SOURCES;
        assert_eq!(variables(english), variables(german));
    }
}
