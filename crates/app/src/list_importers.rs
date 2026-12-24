// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importers of lists that this build holds.

use spwk_import_csv::api::CsvImporter;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ListImporter;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileService;
use spwk_ui::api::ListRequest;

use crate::file_problem::FileProblem;

/// The importers in the order in which the user sees them.
#[derive(Debug)]
pub(crate) struct ListImporters(Vec<Box<dyn ListImporter>>);

impl ListImporters {
    /// Every importer of this build.
    pub(crate) fn built_in() -> Self {
        Self(vec![Box::new(CsvImporter)])
    }

    /// What the importers say about themselves.
    pub(crate) fn descriptors(&self) -> Vec<ListImporterDescriptor> {
        self.0.iter().map(|one| one.descriptor()).collect()
    }

    /// Reads the list that `request` names.
    pub(crate) fn read(
        &self,
        files: &dyn FileService,
        request: &ListRequest,
    ) -> Result<ImportedList, FileProblem> {
        let mut all = self.0.iter();
        let importer = all.find(|one| one.descriptor().component.id == request.importer);
        let importer = importer.ok_or(FileProblem::NoComponent(request.importer.as_str()))?;
        let limit = ByteLimit::new(importer.size_limit());
        let content = files.read(&request.file, limit)?;
        Ok(importer.read(&content, request.separator)?)
    }
}
