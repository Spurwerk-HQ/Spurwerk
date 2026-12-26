// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port of an exporter that writes documents.

use std::fmt::Debug;

use spwk_document::api::Document;
use spwk_ports_component::api::ComponentDescriptor;

use crate::exporter::ExportError;
use crate::exporter::FileType;

/// What an exporter of documents says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentExporterDescriptor {
    /// What every component says.
    pub component: ComponentDescriptor,
    /// What it writes.
    pub file: FileType,
    /// How many pages a file holds.
    pub pages: PageCount,
    /// How it draws them.
    pub graphics: Graphics,
    /// What it does with a document that lacks something.
    pub findings: FindingPolicy,
    /// What it does with the data of a document.
    pub data: DataPolicy,
}

/// How many pages a file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageCount {
    /// Only one.
    One,
    /// As many as the document needs.
    Any,
}

/// How a format draws a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Graphics {
    /// With lines that are sharp at every size.
    Vector,
    /// With as many pixels as the document says.
    Pixels,
}

/// What happens to a document whose check has an open finding (ADR-0013 rule 9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindingPolicy {
    /// It is not written.
    Refuse,
    /// It is written as it is.
    Write,
}

/// What happens to the data that go with a document (ADR-0013 rule 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataPolicy {
    /// The file holds them beside its pages.
    Embed,
    /// The format has no place for them, and a document with data is not written.
    Refuse,
}

/// Writes documents in one format (07 §3.1).
pub trait DocumentExporter: Debug + Send {
    /// What the exporter says about itself.
    fn descriptor(&self) -> DocumentExporterDescriptor;

    /// The content of the file; the same document always gives the same bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if the document has open findings or data that the exporter refuses, or if
    /// the format cannot hold it.
    fn export(&self, document: &Document) -> Result<Vec<u8>, ExportError>;
}
