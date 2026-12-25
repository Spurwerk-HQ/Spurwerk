// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importers that this build holds.

use spwk_import_anyrail::api::AnyrailImporter;
use spwk_import_anyrail::api::AnyrailLayoutImporter;
use spwk_import_wintrack::api::WintrackImporter;
use spwk_import_xtrackcad::api::XtrackcadImporter;
use spwk_import_xtrackcad::api::XtrackcadLayoutImporter;
use spwk_interchange_omrif::api::OmrifImporter;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_ports_platform::api::FileLocation;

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
            articles: vec![Box::new(XtrackcadImporter), Box::new(AnyrailImporter)],
            layouts: vec![
                Box::new(XtrackcadLayoutImporter),
                Box::new(WintrackImporter),
                Box::new(AnyrailLayoutImporter),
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

    /// The importer of articles for the extension of `file`.
    pub(crate) fn for_articles(
        &self,
        file: &FileLocation,
    ) -> Result<&dyn CatalogueImporter, ImportError> {
        let mut all = self.articles.iter();
        let found = all.find(|one| is_of_type(file, one.descriptor().file));
        found.map(|one| &**one).ok_or(ImportError::OtherKind)
    }

    /// The importer of layouts for the extension of `file`.
    pub(crate) fn for_layout(
        &self,
        file: &FileLocation,
    ) -> Result<&dyn LayoutImporter, ImportError> {
        let mut all = self.layouts.iter();
        let found = all.find(|one| {
            let mut files = one.descriptor().files.iter();
            files.any(|kind| is_of_type(file, *kind))
        });
        found.map(|one| &**one).ok_or(ImportError::OtherKind)
    }
}

/// Whether the extension of `file` is that of `kind`, whatever the case of its letters.
fn is_of_type(file: &FileLocation, kind: FileType) -> bool {
    let extension = file.as_path().extension();
    extension.is_some_and(|extension| extension.eq_ignore_ascii_case(kind.extension))
}
