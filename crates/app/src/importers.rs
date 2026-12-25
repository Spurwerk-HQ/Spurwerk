// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importers that this build holds.

use spwk_import_wintrack::api::WintrackImporter;
use spwk_import_xtrackcad::api::XtrackcadImporter;
use spwk_import_xtrackcad::api::XtrackcadLayoutImporter;
use spwk_interchange_omrif::api::OmrifImporter;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_ports_platform::api::FileLocation;

use crate::file_problem::FileProblem;

/// The importers in the order in which the user sees them.
#[derive(Debug)]
pub(crate) struct Importers {
    articles: Vec<Box<dyn CatalogueImporter>>,
    layouts: Vec<Box<dyn LayoutImporter>>,
}

impl Importers {
    /// Every importer of this build.
    pub(crate) fn built_in() -> Self {
        Self {
            articles: vec![Box::new(XtrackcadImporter)],
            layouts: vec![
                Box::new(XtrackcadLayoutImporter),
                Box::new(WintrackImporter),
                Box::new(OmrifImporter),
            ],
        }
    }

    /// What the importers of articles say about themselves.
    pub(crate) fn of_articles(&self) -> Vec<CatalogueImporterDescriptor> {
        self.articles.iter().map(|one| one.descriptor()).collect()
    }

    /// What the importers of layouts say about themselves.
    pub(crate) fn of_layouts(&self) -> Vec<LayoutImporterDescriptor> {
        self.layouts.iter().map(|one| one.descriptor()).collect()
    }

    /// The importer of articles with this ID.
    pub(crate) fn find(&self, id: ComponentId) -> Result<&dyn CatalogueImporter, FileProblem> {
        let mut all = self.articles.iter();
        let found = all.find(|one| one.descriptor().component.id == id);
        let missing = FileProblem::NoComponent(id.as_str());
        found.map(|one| &**one).ok_or(missing)
    }

    /// The importer of layouts for the extension of `file`.
    pub(crate) fn for_layout(
        &self,
        file: &FileLocation,
    ) -> Result<&dyn LayoutImporter, ImportError> {
        let mut all = self.layouts.iter();
        let found = all.find(|one| has_type_of(file, one.descriptor().files));
        found.map(|one| &**one).ok_or(ImportError::OtherKind)
    }
}

/// Whether the extension of `file` is that of one of the `types`.
pub(crate) fn has_type_of(file: &FileLocation, types: &[FileType]) -> bool {
    let extension = file.as_path().extension();
    extension.is_some_and(|extension| {
        let mut types = types.iter();
        types.any(|one| extension.eq_ignore_ascii_case(one.extension))
    })
}
