// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importers that this build holds.

use spwk_import_xtrackcad::api::XtrackcadImporter;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;

use crate::project_files::FileProblem;

/// The importers in the order in which the user sees them.
#[derive(Debug)]
pub(crate) struct Importers {
    all: Vec<Box<dyn CatalogueImporter>>,
}

impl Importers {
    /// Every importer of this build.
    pub(crate) fn built_in() -> Self {
        Self {
            all: vec![Box::new(XtrackcadImporter)],
        }
    }

    /// What the importers say about themselves.
    pub(crate) fn descriptors(&self) -> Vec<CatalogueImporterDescriptor> {
        self.all.iter().map(|one| one.descriptor()).collect()
    }

    /// The importer with this ID.
    pub(crate) fn find(&self, id: ComponentId) -> Result<&dyn CatalogueImporter, FileProblem> {
        let mut all = self.all.iter();
        let found = all.find(|one| one.descriptor().component.id == id);
        let missing = FileProblem::NoComponent(id.as_str());
        found.map(|one| &**one).ok_or(missing)
    }
}
