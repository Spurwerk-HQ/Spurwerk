// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check request bindings, revision tags, cache policy and upload interop.

use serde_json::{Value, json};

const INTEROP: &str = "Upload-Draft-Interop-Version";
const VERSION: u8 = 11;
const REQUEST: &str = "#/components/parameters/uploadDraft";

fn spec() -> Value {
    serde_json::from_str(include_str!("../../openapi.json")).unwrap()
}

fn operations(api: &Value) -> impl Iterator<Item = &Value> {
    api["paths"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|path| path.as_object().unwrap().values())
}

fn resolve<'a>(api: &'a Value, value: &'a Value) -> &'a Value {
    let Some(reference) = value.get("$ref") else {
        return value;
    };
    assert_eq!(value.as_object().unwrap().len(), 1);
    let path = reference.as_str().unwrap().strip_prefix('#').unwrap();
    api.pointer(path).expect("local reference")
}

fn header<'a>(response: &'a Value, name: &str) -> Option<&'a Value> {
    let mut matches = response["headers"]
        .as_object()?
        .iter()
        .filter(|(candidate, _)| candidate.eq_ignore_ascii_case(name));
    let (_, value) = matches.next()?;
    assert!(matches.next().is_none(), "ambiguous {name}");
    Some(value)
}

fn parameters(operation: &Value) -> impl Iterator<Item = &Value> {
    operation
        .get("parameters")
        .into_iter()
        .flat_map(|parameters| parameters.as_array().unwrap())
}

fn revision_schema() -> Value {
    json!({"type":"string","pattern":r#"^"[A-Za-z0-9_-]{1,64}"$"#})
}

#[test]
fn record_targets_and_retry_parameters_are_mandatory_and_unique() {
    let api = spec();
    let identifier = json!({"$ref":"./exchange.json#/$defs/id"});
    let revision = revision_schema();
    for operation in operations(&api) {
        let name = operation["operationId"].as_str().unwrap();
        let change = matches!(name, "edit" | "applyStock");
        for (field, location, schema, needed) in [
            (
                "inventory",
                "path",
                &identifier,
                operation.get("security").is_none(),
            ),
            ("record", "path", &identifier, change || name == "preview"),
            ("operation", "path", &identifier, name == "outcome"),
            ("generation", "query", &identifier, name == "outcome"),
            (
                "Idempotency-Key",
                "header",
                &identifier,
                change || matches!(name, "create" | "uploadCreate"),
            ),
            ("If-Match", "header", &revision, change),
        ] {
            let mut candidates = parameters(operation)
                .map(|p| resolve(&api, p))
                .filter(|rule| {
                    let key = rule["name"].as_str().unwrap();
                    if location == "header" {
                        key.eq_ignore_ascii_case(field)
                    } else {
                        key == field
                    }
                });
            let first = candidates.next();
            assert_eq!(first.is_some(), needed, "{name} {field}");
            assert!(candidates.next().is_none(), "duplicate {name} {field}");
            if let Some(rule) = first {
                assert_eq!(rule["in"], location, "{name} {field}");
                assert_eq!(rule["required"], true, "{name} {field}");
                assert_eq!(&rule["schema"], schema, "{name} {field}");
            }
        }
    }
}

#[test]
fn only_revision_bearing_responses_expose_a_strong_tag() {
    let api = spec();
    let revision = revision_schema();
    for operation in operations(&api) {
        let name = operation["operationId"].as_str().unwrap();
        for (status, response) in operation["responses"].as_object().unwrap() {
            let required = matches!(
                (name, status.as_str()),
                ("create", "201")
                    | ("preview" | "outcome", "200")
                    | ("edit" | "applyStock", "200" | "412")
                    | ("download", "200" | "206")
            );
            let tag = header(resolve(&api, response), "ETag");
            assert_eq!(tag.is_some(), required, "{name} {status}");
            if let Some(tag) = tag {
                let rule = resolve(&api, tag);
                assert_eq!(rule["required"], true, "{name} {status}");
                assert_eq!(rule["schema"], revision, "{name} {status}");
            }
        }
    }
}

#[test]
fn every_response_forbids_cache_storage() {
    let api = spec();
    let expected = json!({"required":true,"schema":{"const":"no-store"}});
    let mut count = 0;
    for operation in operations(&api) {
        for (status, response) in operation["responses"].as_object().unwrap() {
            let rule = header(resolve(&api, response), "Cache-Control");
            assert_eq!(
                rule.map(|field| resolve(&api, field)),
                Some(&expected),
                "{} {status}",
                operation["operationId"]
            );
            count += 1;
        }
    }
    assert_eq!(count, 40);
}

#[test]
fn only_upload_requests_require_the_draft_version() {
    let api = spec();
    let expected = json!({"$ref":REQUEST});
    let mut uploads = Vec::new();
    for operation in operations(&api) {
        let name = operation["operationId"].as_str().unwrap();
        let mut versions = parameters(operation).filter(|parameter| {
            let definition = resolve(&api, parameter);
            definition["in"] == "header"
                && definition["name"]
                    .as_str()
                    .unwrap()
                    .eq_ignore_ascii_case(INTEROP)
        });
        if let Some(version) = versions.next() {
            assert_eq!(version, &expected, "{name}");
            assert!(versions.next().is_none(), "duplicate version on {name}");
            uploads.push(name);
        }
    }
    uploads.sort_unstable();
    assert_eq!(
        uploads,
        [
            "uploadAppend",
            "uploadCancel",
            "uploadCreate",
            "uploadOffset"
        ]
    );
    let rule = resolve(&api, &expected);
    assert_eq!(rule["required"], true);
    assert_eq!(rule["schema"], json!({"type":"integer","const":VERSION}));
}

#[test]
fn interim_replies_echo_the_version_and_distinguish_announcement_from_progress() {
    const MAX_DOCUMENT: u32 = 50 * 1024 * 1024;

    let api = spec();
    let expected = json!({"required":true,"schema":{"type":"integer","const":VERSION}});
    let offset = json!({"type":"integer","minimum":0,"maximum":MAX_DOCUMENT});
    let mut replies = Vec::new();
    for operation in operations(&api) {
        let Some(reply) = operation["responses"].get("104") else {
            continue;
        };
        let name = operation["operationId"].as_str().unwrap();
        let location = header(reply, "Location");
        let progress = header(reply, "Upload-Offset").expect("progress field");
        assert_eq!(header(reply, INTEROP), Some(&expected));
        assert_eq!(progress["schema"], offset);
        match name {
            "uploadCreate" => {
                assert_eq!(location.unwrap()["required"], true);
                assert_eq!(header(reply, "Upload-Limit").unwrap()["required"], true);
                assert_eq!(progress["required"], false);
            }
            "uploadAppend" => {
                assert!(location.is_none());
                assert_eq!(progress["required"], true);
            }
            _ => panic!("unexpected interim response for {name}"),
        }
        replies.push(name);
    }
    replies.sort_unstable();
    assert_eq!(replies, ["uploadAppend", "uploadCreate"]);
}
