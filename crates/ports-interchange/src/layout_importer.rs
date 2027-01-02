// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port that opens layouts of other programs (R-IO-2, R-IO-8a, R-IO-17).

use std::fmt::Debug;

use spwk_ports_component::api::ComponentDescriptor;

use crate::catalogue_importer::ImportError;
use crate::exporter::FileType;
use crate::imported_layout::ImportedLayout;

/// What an importer of layouts says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutImporterDescriptor {
    /// What every component says; its name tells the program whose files it reads.
    pub component: ComponentDescriptor,
    /// The types of file that it reads, the usual one first.
    pub files: &'static [FileType],
}

/// Reads layouts from the files of another program (07 §3.1).
pub trait LayoutImporter: Debug + Send {
    /// What the importer says about itself.
    fn descriptor(&self) -> LayoutImporterDescriptor;

    /// The size in bytes above which [`read`](Self::read) refuses a file.
    fn size_limit(&self) -> u64;

    /// Reads a file; the same bytes always give the same layout.
    ///
    /// # Errors
    ///
    /// The error says why nothing of the file can be imported.
    fn read(&self, file: &[u8]) -> Result<ImportedLayout, ImportError>;
}
