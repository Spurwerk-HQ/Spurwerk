// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts list as CSV.

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::Exporter;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_ports_interchange::api::FileType;
use spwk_shared_kernel::api::MessageId;

use crate::csv;
use crate::row;

const HEADER: [&str; 12] = [
    "kind",
    "quantity",
    "brand",
    "number",
    "name",
    "track system",
    "track laid (mm)",
    "source tool",
    "source collection",
    "unit price",
    "total price",
    "currency",
];

/// Writes the parts that a layout needs for spreadsheets.
#[derive(Clone, Copy, Debug, Default)]
pub struct PartsCsv;

impl Exporter for PartsCsv {
    fn descriptor(&self) -> ExporterDescriptor {
        ExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-parts-csv"),
                name: MessageId::new("export-csv-name"),
                description: MessageId::new("export-csv-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            content: ExportedContent::PartsList,
            file: FileType {
                name: MessageId::new("file-type-csv"),
                extension: "csv",
                media_type: "text/csv",
            },
        }
    }

    fn export(&self, source: ExportSource<'_>) -> Result<Vec<u8>, ExportError> {
        let mut file = String::new();
        csv::add_record(&mut file, HEADER);
        for row in row::rows(source) {
            let quantity = row.quantity.map(|quantity| quantity.to_string());
            let length = row.track_laid_mm.map(|length| length.to_string());
            let (tool, collection) = row
                .source
                .map(|source| (source.tool, source.collection))
                .unzip();
            let (unit, total, currency) = match row.price {
                Some(price) => (Some(price.unit), price.total, Some(price.currency)),
                None => (None, None, None),
            };
            let texts = [
                quantity,
                row.brand,
                row.number,
                row.name,
                row.track_system,
                length,
                tool,
                collection,
                unit,
                total,
                currency,
            ];
            let texts = texts.iter().map(|text| text.as_deref().unwrap_or_default());
            csv::add_record(&mut file, [row.kind.as_str()].into_iter().chain(texts));
        }
        Ok(file.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::check_exporter;

    use super::*;
    use crate::sample;

    #[test]
    fn the_contract_holds() {
        assert_eq!(check_exporter(&PartsCsv, &sample::projects()), Ok(()));
    }
}
