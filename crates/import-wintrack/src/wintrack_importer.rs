// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer of WinTrack plans behind its port.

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

use crate::plan_layout;
use crate::plan_reader;

/// The largest file.
const MOST_BYTES: u64 = 4 * 1024 * 1024;

/// Reads the plans of WinTrack.
#[derive(Clone, Copy, Debug, Default)]
pub struct WintrackImporter;

impl LayoutImporter for WintrackImporter {
    fn descriptor(&self) -> LayoutImporterDescriptor {
        const FILES: &[FileType] = &[FileType {
            name: MessageId::new("file-type-tra"),
            extension: "tra",
            media_type: "application/octet-stream",
        }];
        LayoutImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-wintrack"),
                name: MessageId::new("import-wintrack-name"),
                description: MessageId::new("import-wintrack-description"),
                extension_point: ExtensionPoint::Importer,
                origin: Origin::BuiltIn,
            },
            files: FILES,
        }
    }

    fn size_limit(&self) -> u64 {
        MOST_BYTES
    }

    fn read(&self, file: &[u8]) -> Result<ImportedLayout, ImportError> {
        if u64::try_from(file.len()).map_or(true, |size| size > MOST_BYTES) {
            return Err(ImportError::TooLarge);
        }
        Ok(plan_layout::layout(&plan_reader::read(file)?))
    }
}
