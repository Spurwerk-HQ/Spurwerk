// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a layout needs beside a list from a file as CSV.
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
use spwk_project::api::ArticleUse;
use spwk_project::api::Balance;
use spwk_project::api::ComparedPart;
use spwk_project::api::PartComparison;
use spwk_shared_kernel::api::MessageId;

use crate::csv;
use crate::csv::CsvFile;

const HEADER: [&str; 6] = ["brand", "number", "name", "needed", "in file", "difference"];

/// Writes per article what the layout needs and what the list holds that the user has opened.
#[derive(Clone, Copy, Debug, Default)]
pub struct ComparisonCsv;

impl Exporter for ComparisonCsv {
    fn descriptor(&self) -> ExporterDescriptor {
        ExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-parts-comparison-csv"),
                name: MessageId::new("export-csv-name"),
                description: MessageId::new("export-csv-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            content: ExportedContent::PartsComparison,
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
    let needed = source.project.parts(source.catalogue, |_| true);
    let comparison = PartComparison::new(&needed, source.listed);
    let mut file = CsvFile::new(HEADER);
    for part in &comparison.parts {
        let (brand, number) = part.article();
        let name = name(part, source).unwrap_or_default();
        let needed = csv::quantity(part.needed);
        let held = csv::quantity(part.held);
        let difference = difference(part.balance());
        file.add([brand, number, name, &needed, &held, &difference]);
    }
    file
}

/// What the Project calls the part, or else what the file or the Catalogue does.
fn name<'a>(part: &'a ComparedPart, source: ExportSource<'a>) -> Option<&'a str> {
    let kind = part.kind.as_ref();
    let own = match kind.and_then(|kind| kind.article()) {
        Some(ArticleUse::Embedded(article)) => article.name(source.language),
        Some(ArticleUse::Referenced(_) | ArticleUse::Lost(_)) | None => None,
    };
    own.or_else(|| part.listed.as_ref()?.name_in(source.language))
}

/// What the file holds less what the layout needs; empty where one of them is not known.
fn difference(balance: Balance) -> String {
    match balance {
        Balance::Missing(count) => format!("-{count}"),
        Balance::Exact => "0".to_owned(),
        Balance::Spare(count) => count.to_string(),
        Balance::Unknown => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::check_exporter;

    use super::*;
    use crate::sample;

    #[test]
    fn the_contract_holds() {
        assert_eq!(check_exporter(&ComparisonCsv, &sample::projects()), Ok(()));
    }
}
