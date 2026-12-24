// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The published schema and examples say what the code writes.

use jsonschema::Validator;
use serde_json::Value;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::Exporter;
use spwk_testkit::api::Specification;

use crate::comparison_csv::ComparisonCsv;
use crate::listed_csv::ListedCsv;
use crate::parts_csv::PartsCsv;
use crate::parts_json::PartsJson;
use crate::parts_json::PartsList;
use crate::sample;

const SCHEMA: &str = "schemas/parts-list-1.json";

fn written(exporter: &dyn Exporter, language: &str) -> String {
    let project = sample::mixed();
    let source = ExportSource {
        project: &project,
        catalogue: &sample::catalogue(),
        prices: &sample::prices(),
        listed: &sample::listed(),
        language,
    };
    String::from_utf8(exporter.export(source).unwrap()).unwrap()
}

#[test]
fn the_published_schema_and_examples_are_those_of_the_code() {
    let specification = Specification::new("parts-list");
    let schema = specification.schema::<PartsList<'_>>(SCHEMA);
    assert_eq!(specification.check_json(SCHEMA, &schema), Ok(()));
    let validator = Validator::new(&schema).unwrap();
    for language in ["en-GB", "de-DE"] {
        let json = written(&PartsJson, language);
        let value: Value = serde_json::from_str(&json).unwrap();
        assert!(validator.is_valid(&value), "{json}");
        let csv = written(&PartsCsv, language);
        for (text, extension) in [(json, "json"), (csv, "csv")] {
            let path = format!("1/examples/{language}.{extension}");
            assert_eq!(specification.check(&path, &text), Ok(()));
        }
    }
}

#[test]
fn the_published_examples_of_an_opened_list_are_those_of_the_code() {
    let specification = Specification::new("listed-parts");
    let exporters: [(&dyn Exporter, &str); 2] =
        [(&ListedCsv, "list"), (&ComparisonCsv, "comparison")];
    for language in ["en-GB", "de-DE"] {
        for (exporter, name) in exporters {
            let path = format!("1/examples/{name}-{language}.csv");
            let csv = written(exporter, language);
            assert_eq!(specification.check(&path, &csv), Ok(()));
        }
    }
}

#[test]
fn the_schema_notices_a_writer_that_no_longer_matches() {
    let schema = Specification::new("parts-list").schema::<PartsList<'_>>(SCHEMA);
    let validator = Validator::new(&schema).unwrap();
    for strange in [
        "{}",
        r#"{"format":"","schemaVersion":1,"language":"","parts":[{}]}"#,
    ] {
        assert!(!validator.is_valid(&serde_json::from_str(strange).unwrap()));
    }
}
