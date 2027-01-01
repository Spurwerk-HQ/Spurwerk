// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the embedded draft's destination and local reference targets.

use serde_json::{Value, json};

const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";
const ROOT: &str = "https://spurwerk.org/schemas/depot/0.1.0-draft.2/";

struct Documents {
    api: Value,
    auth: Value,
    exchange: Value,
}

impl Documents {
    fn embedded() -> Self {
        Self {
            api: serde_json::from_str(include_str!("../../openapi.json")).unwrap(),
            auth: serde_json::from_str(include_str!("../../authorisation.json")).unwrap(),
            exchange: serde_json::from_str(include_str!("../../exchange.json")).unwrap(),
        }
    }

    fn resolve_api(&self, reference: &str) -> bool {
        let Some((group, name)) = reference.rsplit_once('/') else {
            return false;
        };
        let components = &self.api["components"];
        let definitions = match group {
            "#/components/headers" => &components["headers"],
            "#/components/parameters" => &components["parameters"],
            "#/components/responses" => &components["responses"],
            "./authorisation.json#/$defs" => &self.auth["$defs"],
            "./exchange.json#/$defs" => &self.exchange["$defs"],
            _ => return false,
        };
        definitions[name].is_object()
    }
}

// Inspect each node once without following references or loading their identifiers.
fn inspect(node: &Value, resolves: &impl Fn(&str) -> bool) -> usize {
    match node {
        Value::Array(values) => values.iter().map(|value| inspect(value, resolves)).sum(),
        Value::Object(object) => object
            .iter()
            .map(|(key, value)| match key.as_str() {
                "$ref" => {
                    assert!(value.as_str().is_some_and(resolves), "unresolved {value}");
                    1
                }
                "$id" | "$self" | "$schema" | "$dynamicRef" | "jsonSchemaDialect" | "servers"
                | "server" | "webhooks" | "callbacks" | "links" | "operationRef"
                | "externalValue" | "externalDocs" | "discriminator" | "openIdConnectUrl"
                | "flows" | "url" => panic!("review {key} before use"),
                _ => inspect(value, resolves),
            })
            .sum(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => 0,
    }
}

#[test]
fn operations_inherit_the_single_synthetic_origin() {
    let mut docs = Documents::embedded();
    let api = docs.api.as_object_mut().unwrap();
    assert_eq!(
        api.remove("servers"),
        Some(json!([{"url":"https://depot.invalid"}]))
    );
    assert_eq!(api.remove("jsonSchemaDialect").unwrap(), DIALECT);
    let schemes = api["components"]["securitySchemes"].as_object().unwrap();
    assert_eq!(schemes.len(), 1);
    assert_eq!(schemes["installation"]["type"], "http");
    assert_eq!(schemes["installation"]["scheme"], "bearer");
    assert_eq!(
        inspect(&docs.api, &|reference| docs.resolve_api(reference)),
        104
    );
}

#[test]
fn both_schemas_resolve_only_their_own_definitions() {
    let docs = Documents::embedded();
    for (mut schema, file, count) in [
        (docs.auth, "authorisation.json", 19),
        (docs.exchange, "exchange.json", 181),
    ] {
        let root = schema.as_object_mut().unwrap();
        assert_eq!(root.remove("$schema").unwrap(), DIALECT);
        assert_eq!(root.remove("$id").unwrap(), format!("{ROOT}{file}"));
        let local = |reference: &str| {
            reference
                .strip_prefix("#/$defs/")
                .is_some_and(|name| schema["$defs"][name].is_object())
        };
        assert_eq!(inspect(&schema, &local), count);
    }
}
