// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The published schemas and examples say what the code does.

use std::collections::BTreeSet;

use jsonschema::Validator;
use schemars::JsonSchema;
use serde_json::Value;
use spwk_format_container::api::Entry;
use spwk_format_container::api::MANIFEST_NAME;
use spwk_format_container::api::Manifest as ContainerManifest;
use spwk_format_container::api::compress;
use spwk_format_container::api::decompress;
use spwk_format_container::api::read_archive;
use spwk_format_container::api::write_archive;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Storage;
use spwk_testkit::api::Specification;

use crate::attachments::AttachmentValue;
use crate::manifest::Manifest;
use crate::parts::CORE;
use crate::parts::HISTORIES;
use crate::parts::articles::ArticlesPart;
use crate::parts::settings::ProjectPart;
use crate::parts::track::TrackPart;
use crate::project_file::ProjectFile;
use crate::sample;

/// The version of the program that the examples name.
const WRITER: &str = "1.0.0";

fn specification() -> Specification {
    Specification::new("project")
}

fn schema<T: JsonSchema>(name: &str) -> (String, Value) {
    let file = schema_file(name, version(name));
    let schema = specification().schema::<T>(&file);
    (file, schema)
}

fn schema_file(name: &str, version: u32) -> String {
    format!("schemas/{name}-{version}.json")
}

/// The present version of the manifest or of a part of the core.
fn version(name: &str) -> u32 {
    let mut parts = CORE.into_iter().zip(HISTORIES);
    let part = parts.find(|(part, _)| part.as_str() == name);
    part.map_or(Manifest::CONTAINER_VERSION, |(_, history)| {
        history.version()
    })
}

/// The schemas in the order of the entries of a file.
fn schemas() -> [(String, Value); 4] {
    [
        schema::<Manifest>("manifest"),
        schema::<ProjectPart>("project"),
        schema::<ArticlesPart>("articles"),
        schema::<TrackPart>("track"),
    ]
}

/// The JSON of the manifest and of every part of a file.
fn contents(file: &[u8]) -> Vec<(String, Value)> {
    let entries = read_archive(file).unwrap().into_iter();
    entries
        .take(1 + CORE.len())
        .map(|entry| {
            let json = decompress(entry.content);
            let json = json.unwrap_or_else(|_| entry.content.to_vec());
            let name = entry.name.trim_end_matches(".zst").to_owned();
            (name, serde_json::from_slice(&json).unwrap())
        })
        .collect()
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
    for (name, project) in sample::all() {
        let file = ProjectFile::new(WRITER).write(&project).unwrap();
        let contents = contents(&file);
        assert_eq!(contents.len(), validators.len());
        for ((entry, value), validator) in contents.iter().zip(&validators) {
            let errors: Vec<_> = validator
                .iter_errors(value)
                .map(|e| e.to_string())
                .collect();
            assert!(errors.is_empty(), "{name}/{entry}: {errors:?}");
            let file = format!("1/examples/{name}/{entry}");
            assert_eq!(specification().check_json(&file, value), Ok(()));
        }
        for attachment in project.used_attachments() {
            let entry = AttachmentValue::from(attachment).name;
            let file = format!("1/examples/{name}/{entry}");
            let text = str::from_utf8(attachment.content()).unwrap();
            assert_eq!(specification().check(&file, text), Ok(()));
        }
    }
}

/// The file whose entries are published as JSON in `folder`.
fn published(folder: &str) -> (Manifest, Vec<u8>) {
    let read = |name: &str| specification().read(&format!("{folder}/{name}.json"));
    let json = read("manifest").unwrap();
    let manifest: Manifest = serde_json::from_str(&json).unwrap();
    let mut contents = vec![(MANIFEST_NAME.to_owned(), json.into_bytes())];
    for part in &manifest.parts {
        let part_json = read(&part.name).unwrap();
        contents.push((part.entry_name(), compress(part_json.as_bytes()).unwrap()));
    }
    for attachment in &manifest.attachments {
        let text = specification().read(&format!("{folder}/{}", attachment.name));
        contents.push((attachment.name.clone(), text.unwrap().into_bytes()));
    }
    let entries: Vec<_> = contents
        .iter()
        .map(|(name, content)| Entry::new(name, content))
        .collect();
    let file = write_archive(&entries).unwrap();
    (manifest, file)
}

/// Every version that a part ever had stays published with its schema and an example, and each of
/// these examples opens through the migrations.
#[test]
fn every_published_version_still_opens() {
    let mut seen = BTreeSet::new();
    let folders = specification().names("");
    for version in folders.iter().filter(|name| name.parse::<u32>().is_ok()) {
        for example in specification().names(&format!("{version}/examples")) {
            let folder = format!("{version}/examples/{example}");
            let (manifest, file) = published(&folder);
            let opened = ProjectFile::new(WRITER).read(&file).unwrap();
            assert_eq!(opened.access, Access::Editable, "{folder}");
            seen.insert(("manifest".to_owned(), manifest.container_version));
            let parts = manifest.parts.into_iter();
            seen.extend(parts.map(|part| (part.name, part.schema_version)));
        }
    }
    let names = CORE.iter().map(|name| name.as_str());
    for name in names.chain(["manifest"]) {
        for version in 1..=version(name) {
            let has_example = seen.contains(&(name.to_owned(), version));
            assert!(has_example, "no example holds {name} in version {version}");
            let schema = specification().read(&schema_file(name, version));
            assert!(schema.is_ok(), "{name} has no schema of version {version}");
        }
    }
}

#[test]
fn a_schema_notices_a_writer_that_no_longer_matches() {
    let [_, (_, project), ..] = schemas();
    let validator = Validator::new(&project).unwrap();
    for strange in [r#"{"title":"","width":1}"#, "{}", r#"{"title":1}"#] {
        assert!(!validator.is_valid(&serde_json::from_str(strange).unwrap()));
    }
}
