// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_shared_kernel::api::MessageId;

use crate::archive;
use crate::archive::Archive;
use crate::layout;

/// The largest file.
pub(crate) const MOST_BYTES: u64 = 32 * 1024 * 1024;

/// The type of file that holds a plan.
pub(crate) const PLAN: FileType = FileType {
    name: MessageId::new("file-type-any"),
    extension: "any",
    media_type: "application/octet-stream",
};

/// Reads the plans of AnyRail.
#[derive(Clone, Copy, Debug, Default)]
pub struct AnyrailLayoutImporter;

impl LayoutImporter for AnyrailLayoutImporter {
    fn descriptor(&self) -> LayoutImporterDescriptor {
        LayoutImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-anyrail-layout"),
                name: MessageId::new("import-anyrail-layout-name"),
                description: MessageId::new("import-anyrail-layout-description"),
                extension_point: ExtensionPoint::Importer,
                origin: Origin::BuiltIn,
            },
            files: &[PLAN],
        }
    }

    fn size_limit(&self) -> u64 {
        MOST_BYTES
    }

    fn read(&self, file: &[u8]) -> Result<ImportedLayout, ImportError> {
        let archive = open(file)?;
        let plan = archive.plan().ok_or(ImportError::Damaged)?;
        Ok(layout::layout(plan))
    }
}

/// Reads the objects of a file that is not too large.
pub(crate) fn open(file: &[u8]) -> Result<Archive, ImportError> {
    if u64::try_from(file.len()).map_or(true, |size| size > MOST_BYTES) {
        return Err(ImportError::TooLarge);
    }
    archive::read(file)
}
