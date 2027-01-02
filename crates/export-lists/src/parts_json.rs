// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts list as JSON.

use serde::Serialize;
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

use crate::row;
use crate::row::Row;

const FORMAT: &str = "org.spurwerk.parts-list";
pub(crate) const SCHEMA_VERSION: u32 = 1;

/// The parts that a layout needs.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) struct PartsList<'a> {
    /// Always `org.spurwerk.parts-list`.
    format: &'a str,
    /// The version of this format.
    schema_version: u32,
    /// The language of the names, as a BCP 47 tag.
    language: &'a str,
    /// The parts: articles by brand and number, then track without an article, then joiners.
    parts: Vec<Row>,
}

/// Writes the parts that a layout needs for other programs.
#[derive(Clone, Copy, Debug, Default)]
pub struct PartsJson;

impl Exporter for PartsJson {
    fn descriptor(&self) -> ExporterDescriptor {
        ExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-parts-json"),
                name: MessageId::new("export-json-name"),
                description: MessageId::new("export-json-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            content: ExportedContent::PartsList,
            file: FileType {
                name: MessageId::new("file-type-json"),
                extension: "json",
                media_type: "application/json",
            },
            losses: &[],
            formulas: None,
        }
    }

    fn export(&self, source: ExportSource<'_>) -> Result<Vec<u8>, ExportError> {
        let list = PartsList {
            format: FORMAT,
            schema_version: SCHEMA_VERSION,
            language: source.language,
            parts: row::rows(source),
        };
        let mut file = serde_json::to_vec_pretty(&list)
            .map_err(|error| ExportError::NotRepresentable(error.to_string()))?;
        file.push(b'\n');
        Ok(file)
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::check_exporter;

    use super::*;
    use crate::sample;

    #[test]
    fn the_contract_holds() {
        assert_eq!(check_exporter(&PartsJson, &sample::projects()), Ok(()));
    }
}
