// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port that brings articles of other programs into the Catalogue (R-IO-1, R-IO-17).

use std::fmt::Debug;

use spwk_catalogue::api::ImportedSet;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_shared_kernel::api::plain_line;
use spwk_shared_kernel::api::shortened;

use crate::exporter::FileType;

/// What an importer says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogueImporterDescriptor {
    /// What every component says; its name tells the program whose files it reads.
    pub component: ComponentDescriptor,
    /// The types of files that it reads, the usual one first.
    pub files: &'static [FileType],
}

/// Why an entry of a file does not become an article.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkipReason {
    /// The entry names no scale, or one that is not known.
    Scale,
    /// A line of the entry cannot be read.
    Unreadable,
    /// No way leads through the track, or its parts do not join.
    Shape,
    /// The file holds pieces of different shapes with its number.
    OtherShapes,
    /// It is flexible track, which has no shape of its own.
    Flexible,
    /// It names another file, whose articles have to be imported from there.
    OtherFile,
    /// One of its texts is longer than a Project stores.
    LongText,
}

/// The most characters that a list shows of the name of an entry.
const LONGEST_NAME: usize = 200;

/// An entry of a file that does not become an article.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedEntry {
    /// What the file calls it.
    pub name: String,
    /// The number of its first line, from 1, in a file that consists of lines.
    pub line: Option<usize>,
    /// Why it is left out.
    pub reason: SkipReason,
}

impl SkippedEntry {
    /// An entry of which the beginning of a long name is told.
    #[must_use]
    pub fn new(name: &str, line: Option<usize>, reason: SkipReason) -> Self {
        Self {
            name: shortened(plain_line(name).trim(), LONGEST_NAME).to_owned(),
            line,
            reason,
        }
    }
}

/// What a file holds, for the preview before anything changes.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedArticles {
    /// The articles with the file that they come from.
    pub set: ImportedSet,
    /// The entries that are left out.
    pub skipped: Vec<SkippedEntry>,
    /// The number of entries that are no track, such as buildings and vehicles.
    pub other_entries: usize,
}

/// Why nothing of a file can be imported.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ImportError {
    /// The file is of another kind.
    #[error("the file is of another kind")]
    OtherKind,
    /// The importer does not know this version of the format.
    #[error("the file has the unknown format version {0}")]
    OtherVersion(String),
    /// The file is damaged so that nothing of it can be read.
    #[error("the file is damaged")]
    Damaged,
    /// The file exceeds a limit of the importer.
    #[error("the file is larger than the importer allows")]
    TooLarge,
}

/// Reads articles from the files of another program (07 §3.1).
pub trait CatalogueImporter: Debug + Send {
    /// What the importer says about itself.
    fn descriptor(&self) -> CatalogueImporterDescriptor;

    /// The size in bytes above which [`read`](Self::read) refuses a file.
    fn size_limit(&self) -> u64;

    /// Reads a file; the same bytes always give the same articles with the same IDs. `name` is that
    /// of the file, which its data set takes where the content has none.
    ///
    /// # Errors
    ///
    /// The error says why nothing of the file can be imported.
    fn read(&self, file: &[u8], name: &str) -> Result<ImportedArticles, ImportError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_an_entry_is_shown_as_it_is_written_up_to_a_limit() {
        let told = |name: &str| SkippedEntry::new(name, None, SkipReason::Scale).name;
        assert_eq!(told(" \u{202e}more\u{1}.xtp "), "more.xtp");
        assert_eq!(told(&"n".repeat(200)), "n".repeat(200));
        assert_eq!(told(&"n".repeat(201)), "n".repeat(200));
    }
}
