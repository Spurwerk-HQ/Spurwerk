// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer of layouts behind its port.

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::MessageId;

use crate::archive;
use crate::decoding;
use crate::layout;

/// The largest file, and the largest layout in an archive.
const MOST_BYTES: u64 = 64 * 1024 * 1024;

/// Reads the layouts of XTrackCAD.
#[derive(Clone, Copy, Debug, Default)]
pub struct XtrackcadLayoutImporter;

impl LayoutImporter for XtrackcadLayoutImporter {
    fn descriptor(&self) -> LayoutImporterDescriptor {
        const FILES: &[FileType] = &[
            FileType {
                name: MessageId::new("file-type-xtc"),
                extension: "xtc",
                media_type: "text/plain",
            },
            FileType {
                name: MessageId::new("file-type-xtce"),
                extension: "xtce",
                media_type: "application/zip",
            },
            FileType {
                name: MessageId::new("file-type-xti"),
                extension: "xti",
                media_type: "text/plain",
            },
            FileType {
                name: MessageId::new("file-type-xtc-backup"),
                extension: "bkp",
                media_type: "text/plain",
            },
            FileType {
                name: MessageId::new("file-type-xtc-backup"),
                extension: "ckp",
                media_type: "text/plain",
            },
        ];
        LayoutImporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("import-xtrackcad-layout"),
                name: MessageId::new("import-xtrackcad-layout-name"),
                description: MessageId::new("import-xtrackcad-layout-description"),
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
        if archive::is_archive(file) {
            let unpacked = archive::layout(file, MOST_BYTES)?;
            let mut layout = layout::read(&decoding::text(&unpacked.layout))?;
            if unpacked.attachments > 0 {
                let left_out = &mut layout.left_out;
                left_out.insert(LeftOut::Attachments, unpacked.attachments);
            }
            return Ok(layout);
        }
        layout::read(&decoding::text(file))
    }
}
