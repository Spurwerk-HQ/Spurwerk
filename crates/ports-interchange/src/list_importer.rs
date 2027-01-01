// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port that reads lists of articles that others wrote (R-IO-7).

use std::fmt::Debug;

use spwk_ports_component::api::ComponentDescriptor;

use crate::catalogue_importer::ImportError;
use crate::exporter::FileType;

/// What an importer of lists says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListImporterDescriptor {
    /// What every component says.
    pub component: ComponentDescriptor,
    /// What it reads.
    pub file: FileType,
}

/// What stands between the fields of a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Separator {
    /// A semicolon.
    Semicolon,
    /// A comma.
    Comma,
    /// A tab.
    Tab,
}

impl Separator {
    /// Every separator, in the order in which the user sees them.
    pub const ALL: [Self; 3] = [Self::Semicolon, Self::Comma, Self::Tab];
}

/// A line of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedRecord {
    /// The number of its first line in the file, from 1.
    pub line: usize,
    /// Its fields in the order of the columns, without the spaces around them, each as one line that
    /// is shown as it is written.
    pub fields: Vec<String>,
}

/// What a file holds, before anyone says what its columns mean.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedList {
    /// What stands between the fields.
    pub separator: Separator,
    /// The records that hold something, in the order of the file.
    pub records: Vec<ImportedRecord>,
    /// The lines on which records begin that cannot be read.
    pub unreadable: Vec<usize>,
}

/// Reads lists of articles as tables of texts (07 §3.1).
pub trait ListImporter: Debug + Send {
    /// What the importer says about itself.
    fn descriptor(&self) -> ListImporterDescriptor;

    /// The size in bytes above which [`read`](Self::read) refuses a file.
    fn size_limit(&self) -> u64;

    /// Reads a file with `separator`, or with the one that it recognises.
    ///
    /// # Errors
    ///
    /// The error says why nothing of the file can be imported.
    fn read(&self, file: &[u8], separator: Option<Separator>) -> Result<ImportedList, ImportError>;
}
