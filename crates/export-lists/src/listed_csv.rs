// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts of a list from a file as CSV.
use std::collections::BTreeSet;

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
use crate::csv::CsvFile;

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
            formulas: Some(formulas),
        }
    }

    fn export(&self, source: ExportSource<'_>) -> Result<Vec<u8>, ExportError> {
        Ok(table(source).into_bytes())
    }
}

fn formulas(source: ExportSource<'_>) -> BTreeSet<String> {
    table(source).into_formulas()
}

fn table(source: ExportSource<'_>) -> CsvFile {
    let mut file = CsvFile::new(HEADER);
    for part in &source.listed.parts {
        let quantity = csv::quantity(part.quantity);
        let name = part.name_in(source.language);
        let name = name.unwrap_or_default();
        file.add([&*quantity, &part.brand, &part.number, name]);
    }
    file
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::Catalogue;
    use spwk_prices::api::PriceList;
    use spwk_project::api::ListedPart;
    use spwk_project::api::Project;
    use spwk_testkit::api::check_exporter;

    use super::*;
    use crate::comparison_csv::ComparisonCsv;
    use crate::sample;

    #[test]
    fn the_contract_holds() {
        assert_eq!(check_exporter(&ListedCsv, &sample::projects()), Ok(()));
    }

    #[test]
    fn the_formulas_of_the_list_are_named_and_written() {
        let mut listed = sample::listed();
        listed.parts.push(ListedPart {
            name: "=1+1".to_owned(),
            ..listed.parts[0].clone()
        });
        let source = ExportSource {
            project: &Project::default(),
            catalogue: &Catalogue::default(),
            prices: &PriceList::default(),
            listed: &listed,
            language: "en-GB",
        };
        for exporter in [&ListedCsv as &dyn Exporter, &ComparisonCsv] {
            let formulas = exporter.descriptor().formulas.unwrap();
            assert_eq!(formulas(source), BTreeSet::from(["=1+1".to_owned()]));
            let file = String::from_utf8(exporter.export(source).unwrap()).unwrap();
            assert!(file.contains(",=1+1"), "{file}");
        }
    }
}
