// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer.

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
use spwk_shared_kernel::api::shortened;

use crate::file::File;
use crate::read_layout;
use crate::way::Sheet;

/// The largest file, about sixty times the size of the published example.
const MOST_BYTES: u64 = 32 * 1024 * 1024;
/// The version whose files are read; a file may also name none.
pub(crate) const VERSION: &str = "1.0";
/// The most characters of another version that the refusal shows.
const LONGEST_VERSION: usize = 20;
/// The most curves that the ways of all parts have in all their positions.
const MOST_CURVES: usize = 2_000_000;
const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";
pub(crate) const FILE: FileType = FileType {
    name: MessageId::new("file-type-omrif"),
    extension: "omrif",
    media_type: "application/json",
};

/// Reads track plans in the Open Model Railroad Interchange Format.
#[derive(Clone, Copy, Debug, Default)]
pub struct OmrifImporter;

impl LayoutImporter for OmrifImporter {
    fn descriptor(&self) -> LayoutImporterDescriptor {
        const FILES: &[FileType] = &[FILE];
        LayoutImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-omrif"),
                name: MessageId::new("import-omrif-name"),
                description: MessageId::new("import-omrif-description"),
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
        let file = file.strip_prefix(BYTE_ORDER_MARK).unwrap_or(file);
        let head: Head = serde_json::from_slice(file).map_err(|_error| ImportError::OtherKind)?;
        if let Some(version) = head.version.filter(|version| version != VERSION) {
            let shown = shortened(&version, LONGEST_VERSION).to_owned();
            return Err(ImportError::OtherVersion(shown));
        }
        let file: File = serde_json::from_slice(file).map_err(|_error| ImportError::Damaged)?;
        let attributes = &file.layout.attributes;
        let sheet = Sheet::new(attributes.units, attributes.width);
        let sheet = sheet.ok_or(ImportError::Damaged)?;
        read_layout::read(&file.layout, sheet, MOST_CURVES)
    }
}

/// What tells a file of the format, whatever its version.
#[derive(serde::Deserialize)]
struct Head {
    #[serde(default)]
    version: Option<String>,
    #[serde(rename = "layout")]
    _layout: serde::de::IgnoredAny,
}
