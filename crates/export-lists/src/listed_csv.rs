// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts of a list from a file as CSV.
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::Exporter;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_shared_kernel::api::MessageId;

use crate::csv;

const HEADER: [&str; 4] = ["quantity", "brand", "number", "name"];

/// Writes the parts of the list that the user has opened from a file.
#[derive(Clone, Copy, Debug, Default)]
pub struct ListedCsv;

impl Exporter for ListedCsv {
    fn descriptor(&self) -> ExporterDescriptor {
        ExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-listed-parts-csv"),
                name: MessageId::new("export-csv-name"),
                description: MessageId::new("export-csv-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            content: ExportedContent::ListedParts,
            file: csv::FILE_TYPE,
            losses: &[],
        }
    }

    fn export(&self, source: ExportSource<'_>) -> Result<Vec<u8>, ExportError> {
        let mut file = String::new();
        csv::add_record(&mut file, HEADER);
        for part in &source.listed.parts {
            let quantity = csv::quantity(part.quantity);
            let name = part.name_in(source.language);
            let name = name.unwrap_or_default();
            csv::add_record(&mut file, [&*quantity, &part.brand, &part.number, name]);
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
        assert_eq!(check_exporter(&ListedCsv, &sample::projects()), Ok(()));
    }
}
