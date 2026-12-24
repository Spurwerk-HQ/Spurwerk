// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port of an exporter.

use std::fmt::Debug;

use spwk_document::api::ExportFinding;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;

/// A type of file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileType {
    /// What the user calls such files.
    pub name: MessageId,
    /// The extension without its dot, in lower case.
    pub extension: &'static str,
}

/// What an exporter says about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExporterDescriptor {
    /// What every component says; its name tells what is exported and how.
    pub component: ComponentDescriptor,
    /// What it writes.
    pub file: FileType,
}

/// What is exported.
///
/// Names of the user, the computer and folders are not part of it, so that no file holds them
/// (R-SEC-3).
#[derive(Clone, Copy, Debug)]
pub struct ExportSource<'a> {
    /// The Project.
    pub project: &'a Project,
    /// The tag of the language in which articles are named.
    pub language: &'a str,
}

/// Why nothing is exported.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ExportError {
    /// The format cannot hold something of the Project; the text says what, for the log.
    #[error("the format cannot hold the content: {0}")]
    NotRepresentable(String),
    /// The document lacks something that the format demands.
    #[error("the document has open findings: {0:?}")]
    OpenFindings(Vec<ExportFinding>),
}

/// Writes a Project, or a part of it, in one format (07 §3.1).
pub trait Exporter: Debug + Send {
    /// What the exporter says about itself.
    fn descriptor(&self) -> ExporterDescriptor;

    /// The content of the file; the same source always gives the same bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if the format cannot hold the source.
    fn export(&self, source: ExportSource<'_>) -> Result<Vec<u8>, ExportError>;
}
