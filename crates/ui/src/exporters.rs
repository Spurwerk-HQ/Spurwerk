// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the exporters of this build offer.

use std::sync::Arc;

use spwk_ports_interchange::api::DocumentExporterDescriptor;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::PageCount;
use spwk_project::api::ListedParts;
use spwk_shared_kernel::api::MessageId;

/// The exporters of this build, each kind in the order in which the user sees them.
#[derive(Clone, Debug, Default)]
pub struct Exporters {
    /// Those that write documents.
    pub documents: Vec<DocumentExporterDescriptor>,
    /// Those that read the Project themselves.
    pub projects: Vec<ExporterDescriptor>,
}

/// An exporter for some content.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Format {
    Document(DocumentExporterDescriptor),
    Project(ExporterDescriptor),
}

impl Format {
    pub(crate) const fn name(self) -> MessageId {
        match self {
            Self::Document(exporter) => exporter.component.name,
            Self::Project(exporter) => exporter.component.name,
        }
    }

    pub(crate) const fn description(self) -> MessageId {
        match self {
            Self::Document(exporter) => exporter.component.description,
            Self::Project(exporter) => exporter.component.description,
        }
    }

    /// Whether the file holds words of the program, which are in some language.
    pub(crate) fn has_language(self) -> bool {
        match self {
            Self::Document(_) => true,
            Self::Project(exporter) => exporter.content != ExportedContent::TrackPlan,
        }
    }

    pub(crate) const fn file(self) -> FileType {
        match self {
            Self::Document(exporter) => exporter.file,
            Self::Project(exporter) => exporter.file,
        }
    }
}

impl Exporters {
    /// What at least one exporter writes, with that of the list from a file only while one is
    /// `listed`.
    pub(crate) fn contents(&self, listed: Option<&Arc<ListedParts>>) -> Vec<ExportedContent> {
        let all = ExportedContent::ALL.into_iter();
        let all = all.filter(|content| listed.is_some() || !content.needs_listed_parts());
        all.filter(|content| !self.formats(*content).is_empty())
            .collect()
    }

    /// The exporters whose files hold the data of `content`, which only lists have.
    pub(crate) fn data(&self, content: ExportedContent) -> Vec<ExporterDescriptor> {
        let is_list = content != ExportedContent::TrackPlan;
        let all = self.projects.iter().copied().filter(|_| is_list);
        all.filter(|one| one.content == content).collect()
    }

    /// The exporters that write `content`.
    pub(crate) fn formats(&self, content: ExportedContent) -> Vec<Format> {
        // A plan has one page, and a list as many as it needs.
        let holds = |pages| pages == PageCount::Any || content == ExportedContent::TrackPlan;
        let documents = self.documents.iter().filter(|one| holds(one.pages));
        let projects = self.projects.iter().filter(|one| one.content == content);
        documents
            .map(|one| Format::Document(*one))
            .chain(projects.map(|one| Format::Project(*one)))
            .collect()
    }
}
