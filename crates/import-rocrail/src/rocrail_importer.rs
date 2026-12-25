// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer.

use std::borrow::Cow;

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_interchange::api::VehicleImporter;
use spwk_ports_interchange::api::VehicleImporterDescriptor;
use spwk_shared_kernel::api::MessageId;

use crate::read_plan;

/// The largest file; a plan of a large layout has a few megabytes.
const MOST_BYTES: u64 = 64 * 1024 * 1024;
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// Reads the locomotives and cars in the plans of Rocrail.
#[derive(Clone, Copy, Debug, Default)]
pub struct RocrailImporter;

impl VehicleImporter for RocrailImporter {
    fn descriptor(&self) -> VehicleImporterDescriptor {
        const FILES: &[FileType] = &[FileType {
            name: MessageId::new("file-type-rocrail-plan"),
            extension: "xml",
            media_type: "application/xml",
        }];
        VehicleImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-rocrail"),
                name: MessageId::new("import-rocrail-name"),
                description: MessageId::new("import-rocrail-description"),
                extension_point: ExtensionPoint::Importer,
                origin: Origin::BuiltIn,
            },
            files: FILES,
        }
    }

    fn size_limit(&self) -> u64 {
        MOST_BYTES
    }

    fn read(&self, file: &[u8]) -> Result<ImportedVehicles, ImportError> {
        if u64::try_from(file.len()).map_or(true, |size| size > MOST_BYTES) {
            return Err(ImportError::TooLarge);
        }
        let file = file.strip_prefix(BYTE_ORDER_MARK).unwrap_or(file);
        read_plan::read(&text(file))
    }
}

/// The text of a file, which is Latin-1 where it is not UTF-8.
fn text(file: &[u8]) -> Cow<'_, str> {
    std::str::from_utf8(file).map_or_else(
        |_error| Cow::Owned(file.iter().copied().map(char::from).collect()),
        Cow::Borrowed,
    )
}
