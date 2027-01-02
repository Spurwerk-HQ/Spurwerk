// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer of articles behind its port.

use spwk_catalogue::api::ThirdPartySource;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::MessageId;

use crate::articles;
use crate::label;
use crate::label::TOOL;
use crate::layout_importer;
use crate::layout_importer::MOST_BYTES;
use crate::layout_importer::PLAN;

/// Reads the articles of the track in plans of AnyRail.
#[derive(Clone, Copy, Debug, Default)]
pub struct AnyrailImporter;

impl CatalogueImporter for AnyrailImporter {
    fn descriptor(&self) -> CatalogueImporterDescriptor {
        CatalogueImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-anyrail"),
                name: MessageId::new("import-anyrail-name"),
                description: MessageId::new("import-anyrail-description"),
                extension_point: ExtensionPoint::Importer,
                origin: Origin::BuiltIn,
            },
            files: &[PLAN],
        }
    }

    fn size_limit(&self) -> u64 {
        MOST_BYTES
    }

    fn read(&self, file: &[u8], name: &str) -> Result<ImportedArticles, ImportError> {
        let archive = layout_importer::open(file)?;
        let plan = archive.plan().ok_or(ImportError::Damaged)?;
        let source = ThirdPartySource {
            tool: TOOL.to_owned(),
            collection: label::clean(name),
            licence: None,
            version: ContentHash::of(file).to_string(),
        };
        articles::articles(plan, source)
    }
}
