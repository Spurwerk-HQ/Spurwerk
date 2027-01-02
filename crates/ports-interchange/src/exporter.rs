// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The port of an exporter.

use std::collections::BTreeSet;
use std::fmt::Debug;

use spwk_catalogue::api::Catalogue;
use spwk_document::api::ExportFinding;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_prices::api::PriceList;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;

use crate::export_loss::ExportLoss;

/// A type of file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileType {
    /// What the user calls such files.
    pub name: MessageId,
    /// The extension without its dot, in lower case.
    pub extension: &'static str,
    /// The media type, such as `text/csv`.
    pub media_type: &'static str,
}

/// What the user takes out of a Project.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExportedContent {
    /// The track plan.
    TrackPlan,
    /// The parts that the layout needs.
    PartsList,
    /// The parts of a list that the user has opened from a file.
    ListedParts,
    /// What the layout needs beside what that list holds.
    PartsComparison,
}

impl ExportedContent {
    /// Everything that can be taken out, in the order in which the user sees it.
    pub const ALL: [Self; 4] = [
        Self::TrackPlan,
        Self::PartsList,
        Self::ListedParts,
        Self::PartsComparison,
    ];

    /// Whether it needs a list that the user has opened from a file.
    #[must_use]
    pub const fn needs_listed_parts(self) -> bool {
        match self {
            Self::TrackPlan | Self::PartsList => false,
            Self::ListedParts | Self::PartsComparison => true,
        }
    }
}

/// What an exporter says about itself.
#[derive(Clone, Copy, Debug)]
pub struct ExporterDescriptor {
    /// What every component says; its name tells the format and what it is for.
    pub component: ComponentDescriptor,
    /// What it takes out of a Project.
    pub content: ExportedContent,
    /// What it writes.
    pub file: FileType,
    /// What the format has no place for, in the order in which the user sees it. A list names
    /// what it is about and leaves the rest of the Project aside without a word.
    pub losses: &'static [ExportLoss],
    /// The texts of the file that a spreadsheet program could compute, each once, where such
    /// programs open the format.
    pub formulas: Option<fn(ExportSource<'_>) -> BTreeSet<String>>,
}

/// What is exported.
///
/// Names of the user, the computer and folders are not part of it, so that no file holds them
/// (R-SEC-3).
#[derive(Clone, Copy, Debug)]
pub struct ExportSource<'a> {
    /// The Project.
    pub project: &'a Project,
    /// The Catalogue, which knows the track systems of its articles.
    pub catalogue: &'a Catalogue,
    /// The prices that the user keeps.
    pub prices: &'a PriceList,
    /// The parts of the list that the user has opened from a file; none without such a list.
    pub listed: &'a ListedParts,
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
