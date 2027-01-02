// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The exporter.

use spwk_geometry::api::GeometryError;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::ExportLoss;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::Exporter;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_shared_kernel::api::MessageId;

use crate::omrif_importer::FILE;
use crate::write_layout;

/// Writes the track plan in the Open Model Railroad Interchange Format.
#[derive(Clone, Copy, Debug, Default)]
pub struct OmrifExporter;

impl Exporter for OmrifExporter {
    fn descriptor(&self) -> ExporterDescriptor {
        const LOSSES: &[ExportLoss] = &[
            ExportLoss::UnknownShapes,
            ExportLoss::Articles,
            ExportLoss::Settings,
            ExportLoss::Drawings,
            ExportLoss::Attachments,
            ExportLoss::Layers,
            ExportLoss::UnknownHeights,
            ExportLoss::TrackBeds,
            ExportLoss::SingleRails,
        ];
        ExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-omrif"),
                name: MessageId::new("export-omrif-name"),
                description: MessageId::new("export-omrif-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            content: ExportedContent::TrackPlan,
            file: FILE,
            losses: LOSSES,
            formulas: None,
        }
    }

    fn export(&self, source: ExportSource<'_>) -> Result<Vec<u8>, ExportError> {
        let of_shape = |error: GeometryError| ExportError::NotRepresentable(error.to_string());
        let file = write_layout::file(source.project, source.catalogue).map_err(of_shape)?;
        let mut file = serde_json::to_vec_pretty(&file)
            .map_err(|error| ExportError::NotRepresentable(error.to_string()))?;
        file.push(b'\n');
        Ok(file)
    }
}
