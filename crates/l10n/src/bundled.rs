// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The language packs that ship with the program.

use crate::error::LanguageError;
use crate::pack::CatalogueFile;
use crate::pack::Pack;
use crate::pack::PackSource;
use crate::pack::PlacedMessage;
use crate::pack::Reading;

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
                name: "backup.ftl",
                text: include_str!("../languages/en-GB/backup.ftl"),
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
                name: "gallery.ftl",
                text: include_str!("../languages/en-GB/gallery.ftl"),
            },
            CatalogueFile {
                name: "layout.ftl",
                text: include_str!("../languages/en-GB/layout.ftl"),
            },
            CatalogueFile {
                name: "obstacle.ftl",
                text: include_str!("../languages/en-GB/obstacle.ftl"),
            },
            CatalogueFile {
                name: "packs.ftl",
                text: include_str!("../languages/en-GB/packs.ftl"),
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
                name: "removal.ftl",
                text: include_str!("../languages/en-GB/removal.ftl"),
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
                name: "backup.ftl",
                text: include_str!("../languages/de-DE/backup.ftl"),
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
                name: "gallery.ftl",
                text: include_str!("../languages/de-DE/gallery.ftl"),
            },
            CatalogueFile {
                name: "layout.ftl",
                text: include_str!("../languages/de-DE/layout.ftl"),
            },
            CatalogueFile {
                name: "obstacle.ftl",
                text: include_str!("../languages/de-DE/obstacle.ftl"),
            },
            CatalogueFile {
                name: "packs.ftl",
                text: include_str!("../languages/de-DE/packs.ftl"),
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
                name: "removal.ftl",
                text: include_str!("../languages/de-DE/removal.ftl"),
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

/// The files with the messages of the source language.
pub(crate) fn source_catalogue() -> &'static [CatalogueFile<'static>] {
    let [source, ..] = &SOURCES;
    source.catalogue
}

/// The messages of the source language with their places and variables.
///
/// # Errors
///
/// Returns [`LanguageError`] when a bundled file is wrong, which the tests of this crate rule out.
pub(crate) fn source_messages() -> Result<Vec<PlacedMessage>, LanguageError> {
    let [source, ..] = &SOURCES;
    Ok(Reading::of(source)?.messages)
}

#[cfg(test)]
mod flieder;

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;

    use super::*;
    use crate::expansion;
    use crate::limit::MAX_EXPANDED_BYTES;
    use crate::outline;

    /// The names of the variables of each message, by message ID.
    fn variables(source: &PackSource<'static>) -> BTreeMap<String, BTreeSet<String>> {
        let messages = Reading::of(source).unwrap().messages.into_iter();
        messages
            .map(|message| (message.id, message.variables))
            .collect()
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
