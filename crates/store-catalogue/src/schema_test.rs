// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The published schema and example say what the code does.

use jsonschema::Validator;
use serde_json::Value;
use spwk_catalogue::api::PublishedSet;
use spwk_testkit::api::Specification;
use spwk_testkit::api::sample_published_parts;

use crate::data_set::DataSet;
use crate::import;
use crate::published::write_published;
use crate::sample;

const SCHEMA: &str = "schemas/data-set-1.json";

#[test]
fn the_published_schema_and_examples_are_those_of_the_code() {
    let specification = Specification::new("catalogue");
    let schema = specification.schema::<DataSet>(SCHEMA);
    assert_eq!(specification.check_json(SCHEMA, &schema), Ok(()));

    let imported = import::write(&sample::import('a'), 1).unwrap();
    let published = PublishedSet::new(sample_published_parts()).unwrap();
    let published = write_published(&published).unwrap();
    let validator = Validator::new(&schema).unwrap();
    for (example, json) in [
        ("1/examples/imported.json", imported),
        ("1/examples/published.json", published),
    ] {
        let written: Value = serde_json::from_slice(&json).unwrap();
        let errors: Vec<_> = validator
            .iter_errors(&written)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{example}: {errors:?}");
        assert_eq!(specification.check_json(example, &written), Ok(()));
    }
}
