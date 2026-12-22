// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the response policy and the interop version of the pinned upload draft.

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
        let mut versions = operation
            .get("parameters")
            .into_iter()
            .flat_map(|parameters| parameters.as_array().unwrap())
            .filter(|parameter| {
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
