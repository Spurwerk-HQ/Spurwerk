// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The published schemas and examples say what the code does.

use jsonschema::Validator;
use schemars::JsonSchema;
use serde_json::Value;
use spwk_ports_storage::api::Storage;
use spwk_testkit::api::Specification;

use crate::archive;
use crate::frame;
use crate::manifest::Manifest;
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
    let file = format!("schemas/{name}-1.json");
    let schema = specification().schema::<T>(&file);
    (file, schema)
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

/// The JSON of every entry of a file.
fn contents(file: &[u8]) -> Vec<(String, Value)> {
    let entries = archive::read(file).unwrap().into_iter();
    entries
        .map(|entry| {
            let json = frame::decompress(entry.content);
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
