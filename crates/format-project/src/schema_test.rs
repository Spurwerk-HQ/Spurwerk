// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The published schemas and examples say what the code does.
//!
//! With `SPWK_UPDATE_SPEC` set, the test writes them instead of comparing them.

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use jsonschema::Validator;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde_json::Value;
use spwk_ports_storage::api::Storage;

use crate::archive;
use crate::frame;
use crate::manifest::Manifest;
use crate::parts::articles::ArticlesPart;
use crate::parts::settings::ProjectPart;
use crate::parts::track::TrackPart;
use crate::project_file::ProjectFile;
use crate::sample;

const UPDATE: &str = "SPWK_UPDATE_SPEC";
/// The version of the program that the examples name.
const WRITER: &str = "1.0.0";
const LICENCE: &str = "SPDX-License-Identifier: MIT OR Apache-2.0. \
    SPDX-FileCopyrightText: The Spurwerk contributors";

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/project")
}

fn schema<T: JsonSchema>(name: &str) -> (String, Value) {
    let generator = SchemaSettings::draft2020_12().into_generator();
    let mut schema = generator.into_root_schema_for::<T>();
    let file = format!("{name}-1.json");
    let id = format!("https://spurwerk.org/schemas/project/{file}");
    schema.insert("$id".to_owned(), id.into());
    schema.insert("$comment".to_owned(), LICENCE.into());
    (file, schema.to_value())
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

fn compare(path: &Path, value: &Value) {
    let text = format!("{value:#}\n");
    if env::var_os(UPDATE).is_some() {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        return;
    }
    let published = fs::read_to_string(path).unwrap_or_default();
    assert!(
        published == text,
        "{} differs from the code. A version that a release holds stays as it is; before that, \
         run the test with {UPDATE}=1",
        path.display()
    );
}

#[test]
fn the_published_schemas_are_those_of_the_code() {
    for (file, schema) in schemas() {
        compare(&folder().join("schemas").join(file), &schema);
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
            compare(&folder().join("1/examples").join(name).join(entry), value);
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
