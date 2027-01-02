// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The published schemas and examples say what the code does.

use std::collections::BTreeSet;

use jsonschema::Validator;
use schemars::JsonSchema;
use serde_json::Value;
use spwk_format_container::api::MANIFEST_NAME;
use spwk_format_container::api::Manifest as ContainerManifest;
use spwk_format_container::api::decompress;
use spwk_format_container::api::read_archive;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Storage;
use spwk_testkit::api::Specification;

use crate::collection_file::CollectionFile;
use crate::collection_file::VEHICLES;
use crate::collection_file::file_of;
use crate::manifest::Manifest;
use crate::sample;
use crate::vehicles_part::VehiclesPart;

/// The version of the program that the examples name.
const WRITER: &str = "1.0.0";
const VEHICLES_JSON: &str = "vehicles.json";

fn specification() -> Specification {
    Specification::new("collection")
}

fn schema_file(name: &str, version: u32) -> String {
    format!("schemas/{name}-{version}.json")
}

/// The present versions of the manifest and of the part.
fn versions() -> [(&'static str, u32); 2] {
    [
        ("manifest", Manifest::CONTAINER_VERSION),
        (VEHICLES.name.as_str(), VEHICLES.history.version()),
    ]
}

/// The schemas in the order of the entries of a file.
fn schemas() -> [(String, Value); 2] {
    let [(manifest, first), (vehicles, second)] = versions();
    [
        schema::<Manifest>(schema_file(manifest, first)),
        schema::<VehiclesPart>(schema_file(vehicles, second)),
    ]
}

fn schema<T: JsonSchema>(file: String) -> (String, Value) {
    let schema = specification().schema::<T>(&file);
    (file, schema)
}

/// The JSON of the manifest and of the part.
fn contents(file: &[u8]) -> [(&'static str, Value); 2] {
    let entries = read_archive(file).unwrap();
    let [manifest, vehicles] = entries.as_slice() else {
        panic!("the file has other entries");
    };
    let vehicles = decompress(vehicles.content).unwrap();
    [
        (
            MANIFEST_NAME,
            serde_json::from_slice(manifest.content).unwrap(),
        ),
        (VEHICLES_JSON, serde_json::from_slice(&vehicles).unwrap()),
    ]
}

#[test]
fn the_published_schemas_are_those_of_the_code() {
    for (file, schema) in schemas() {
        assert_eq!(specification().check_json(&file, &schema), Ok(()));
    }
}

#[test]
fn written_files_match_their_schemas_and_the_examples() {
    let validators = schemas().map(|(_, schema)| Validator::new(&schema).unwrap());
    for (name, collection) in sample::all() {
        let file = CollectionFile::new(WRITER).write(&collection).unwrap();
        for ((entry, value), validator) in contents(&file).iter().zip(&validators) {
            let errors: Vec<_> = validator
                .iter_errors(value)
                .map(|e| e.to_string())
                .collect();
            assert!(errors.is_empty(), "{name}/{entry}: {errors:?}");
            let example = format!("1/examples/{name}/{entry}");
            assert_eq!(specification().check_json(&example, value), Ok(()));
        }
    }
}

/// Every version that the manifest or the part ever had stays published with its schema and an
/// example, and each of these examples opens through the migrations.
#[test]
fn every_published_version_still_opens() {
    let mut seen = BTreeSet::new();
    let folders = specification().names("");
    for version in folders.iter().filter(|name| name.parse::<u32>().is_ok()) {
        for example in specification().names(&format!("{version}/examples")) {
            let folder = format!("{version}/examples/{example}");
            let read = |name| specification().read(&format!("{folder}/{name}"));
            let json = read(MANIFEST_NAME).unwrap();
            let vehicles = read(VEHICLES_JSON).unwrap();
            let file = file_of(json.as_bytes(), vehicles.as_bytes()).unwrap();
            let opened = CollectionFile::new(WRITER).read(&file).unwrap();
            assert_eq!(opened.access, Access::Editable, "{folder}");
            let manifest: Manifest = serde_json::from_str(&json).unwrap();
            seen.insert(("manifest".to_owned(), manifest.container_version));
            let parts = manifest.parts.into_iter();
            seen.extend(parts.map(|part| (part.name, part.schema_version)));
        }
    }
    for (name, present) in versions() {
        for version in 1..=present {
            let has_example = seen.contains(&(name.to_owned(), version));
            assert!(has_example, "no example holds {name} in version {version}");
            let schema = specification().read(&schema_file(name, version));
            assert!(schema.is_ok(), "{name} has no schema of version {version}");
        }
    }
}

#[test]
fn a_schema_notices_a_writer_that_no_longer_matches() {
    let [_, (_, vehicles)] = schemas();
    let validator = Validator::new(&vehicles).unwrap();
    for strange in [
        "{}",
        r#"{"vehicles":[{"name":"Shunter"}]}"#,
        r#"{"vehicles":[{"id":1,"widthMm":0}]}"#,
        r#"{"vehicles":[{"id":1,"colour":"red"}]}"#,
    ] {
        let strange_value = serde_json::from_str(strange).unwrap();
        assert!(!validator.is_valid(&strange_value), "{strange}");
    }
}
