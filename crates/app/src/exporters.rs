// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The exporters that this build holds.

use spwk_catalogue::api::Catalogue;
use spwk_document::api::DataFile;
use spwk_document::api::Document;
use spwk_export_image::api::PngExporter;
use spwk_export_lists::api::ComparisonCsv;
use spwk_export_lists::api::ListedCsv;
use spwk_export_lists::api::PartsCsv;
use spwk_export_lists::api::PartsJson;
use spwk_export_print::api::PdfExporter;
use spwk_export_print::api::SvgExporter;
use spwk_interchange_omrif::api::OmrifExporter;
use spwk_l10n::api::Languages;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::DocumentExporter;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::Exporter;
use spwk_prices::api::PriceList;
use spwk_project::api::Project;
use spwk_ui::api::ExportJob;

use crate::file_problem::FileProblem;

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
            projects: vec![
                Box::new(PartsCsv),
                Box::new(PartsJson),
                Box::new(ListedCsv),
                Box::new(ComparisonCsv),
                Box::new(OmrifExporter),
            ],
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
        (catalogue, prices): (&Catalogue, &PriceList),
    ) -> Result<Vec<u8>, FileProblem> {
        let source = |language, listed| ExportSource {
            project,
            catalogue,
            prices,
            listed,
            language,
        };
        let content = match job {
            ExportJob::Project {
                exporter,
                language,
                listed,
            } => {
                let source = source(language, listed);
                self.project_exporter(*exporter)?.export(source)
            }
            ExportJob::Document {
                exporter,
                document,
                data,
                listed,
            } => {
                let mut all = self.documents.iter();
                let found = all.find(|one| one.descriptor().component.id == *exporter);
                let found = found.ok_or_else(|| missing(*exporter))?;
                match data {
                    None => found.export(document),
                    Some(data) => {
                        let mut document = Document::clone(document);
                        let language = document.language.as_deref().unwrap_or_default();
                        let source = source(language, listed);
                        document.data = Some(data_file(self.project_exporter(*data)?, source)?);
                        found.export(&document)
                    }
                }
            }
            ExportJob::Attachment(attachment) => Ok(attachment.content().to_vec()),
        };
        Ok(content?)
    }

    fn project_exporter(&self, id: ComponentId) -> Result<&dyn Exporter, FileProblem> {
        let mut all = self.projects.iter();
        let found = all.find(|one| one.descriptor().component.id == id);
        found.map(Box::as_ref).ok_or_else(|| missing(id))
    }
}

const fn missing(id: ComponentId) -> FileProblem {
    FileProblem::NoComponent(id.as_str())
}

/// What `exporter` writes of `source`, as a file that goes with a document.
fn data_file(exporter: &dyn Exporter, source: ExportSource<'_>) -> Result<DataFile, ExportError> {
    let descriptor = exporter.descriptor();
    let name = match descriptor.content {
        ExportedContent::TrackPlan => "track-plan",
        ExportedContent::PartsList => "parts-list",
        ExportedContent::ListedParts => "listed-parts",
        ExportedContent::PartsComparison => "parts-comparison",
    };
    Ok(DataFile {
        name: format!("{name}.{}", descriptor.file.extension),
        media_type: descriptor.file.media_type,
        description: descriptor.component.name,
        content: exporter.export(source)?,
    })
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
