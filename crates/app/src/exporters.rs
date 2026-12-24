// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The exporters that this build holds.

use spwk_export_image::api::PngExporter;
use spwk_export_lists::api::PartsCsv;
use spwk_export_lists::api::PartsJson;
use spwk_export_print::api::PdfExporter;
use spwk_export_print::api::SvgExporter;
use spwk_l10n::api::Languages;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::DocumentExporter;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::Exporter;
use spwk_project::api::Project;
use spwk_ui::api::ExportJob;

use crate::project_files::FileProblem;

/// The exporters, each kind in the order in which the user sees them.
#[derive(Debug)]
pub(crate) struct Exporters {
    documents: Vec<Box<dyn DocumentExporter>>,
    projects: Vec<Box<dyn Exporter>>,
}

impl Exporters {
    /// Every exporter of this build; documents are set in one of `languages`.
    pub(crate) fn built_in(languages: &Languages) -> Self {
        Self {
            documents: vec![
                Box::new(PdfExporter::new(languages.clone())),
                Box::new(SvgExporter::new(languages.clone())),
                Box::new(PngExporter::new(languages.clone())),
            ],
            projects: vec![Box::new(PartsCsv), Box::new(PartsJson)],
        }
    }

    /// What the exporters say about themselves.
    pub(crate) fn descriptors(&self) -> spwk_ui::api::Exporters {
        let documents = self.documents.iter().map(|one| one.descriptor());
        let projects = self.projects.iter().map(|one| one.descriptor());
        spwk_ui::api::Exporters {
            documents: documents.collect(),
            projects: projects.collect(),
        }
    }

    /// The content of the file that `job` asks for, of `project` or of the document of the job.
    pub(crate) fn export(
        &self,
        job: &ExportJob,
        project: &Project,
    ) -> Result<Vec<u8>, FileProblem> {
        let missing = |id: ComponentId| FileProblem::NoComponent(id.as_str());
        let content = match job {
            ExportJob::Project { exporter, language } => {
                let mut all = self.projects.iter();
                let found = all.find(|one| one.descriptor().component.id == *exporter);
                let found = found.ok_or_else(|| missing(*exporter))?;
                found.export(ExportSource { project, language })
            }
            ExportJob::Document { exporter, document } => {
                let mut all = self.documents.iter();
                let found = all.find(|one| one.descriptor().component.id == *exporter);
                found.ok_or_else(|| missing(*exporter))?.export(document)
            }
            ExportJob::Attachment(attachment) => Ok(attachment.content().to_vec()),
        };
        Ok(content?)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_exporter_has_an_id_of_its_own() {
        let exporters = Exporters::built_in(&Languages::bundled().unwrap()).descriptors();
        let documents = exporters.documents.iter().map(|one| one.component);
        let projects = exporters.projects.iter().map(|one| one.component);
        let ids: Vec<_> = documents
            .chain(projects)
            .map(|one| one.id.as_str())
            .collect();
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    }
}
