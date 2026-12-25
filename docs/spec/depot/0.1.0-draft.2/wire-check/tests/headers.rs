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

const MAX_DOCUMENT: u32 = 50 * 1024 * 1024;

fn pattern(expression: &str) -> Value {
    json!({"type":"string","pattern":format!(r"^{expression}(?![\s\S])")})
}

fn revision_schema() -> Value {
    pattern(r#""[A-Za-z0-9_-]{1,64}""#)
}

fn digest_schema() -> Value {
    pattern("sha-256=:[A-Za-z0-9+/]{43}=:")
}

fn offset_schema() -> Value {
    json!({"type":"integer","minimum":0,"maximum":MAX_DOCUMENT})
}

fn completion_schema() -> Value {
    json!({"enum":["?0","?1"]})
}

fn request_rules(name: &str) -> Vec<Value> {
    if matches!(
        name,
        "requestDeviceCode" | "exchangeDeviceCodeOrRenew" | "revokePairing"
    ) {
        return Vec::new();
    }
    let id = || json!({"$ref":"./exchange.json#/$defs/id"});
    let path =
        |field, schema: Value| json!({"name":field, "in":"path", "required":true,"schema":schema});
    let query = |field, required, schema: Value| json!({"name":field, "in":"query","required":required,"schema":schema});
    let field = |key, required, schema: Value| json!({"name":key,"in":"header","required":required,"schema":schema});
    let complete = || field("Upload-Complete", true, completion_schema());
    let version = || json!({"$ref":REQUEST});
    let key = || field("Idempotency-Key", true, id());
    let mut rules = vec![path("inventory", id())];
    match name {
        "snapshot" => rules.extend([
            query(
                "search",
                false,
                json!({"type":"string","minLength":1,"maxLength":120}),
            ),
            query("cursor", false, id()),
        ]),
        "changes" => rules.push(query("cursor", true, id())),
        "create" => rules.push(key()),
        "preview" => rules.push(path("record", id())),
        "edit" | "applyStock" => rules.extend([
            path("record", id()),
            key(),
            field("If-Match", true, revision_schema()),
        ]),
        "outcome" => rules.extend([path("operation", id()), query("generation", true, id())]),
        "uploadCreate" => rules.extend([
            version(),
            path("category", json!({"enum":["photo","document"]})),
            key(),
            complete(),
            field(
                "Upload-Length",
                true,
                json!({"type":"integer","minimum":1,"maximum":MAX_DOCUMENT}),
            ),
            field("Repr-Digest", true, digest_schema()),
        ]),
        "uploadOffset" | "uploadCancel" => rules.extend([version(), path("upload", id())]),
        "uploadAppend" => rules.extend([
            version(),
            path("upload", id()),
            field("Upload-Offset", true, offset_schema()),
            complete(),
        ]),
        "download" => rules.extend([
            path(
                "category",
                json!({"enum":["photo","document","receipt","warranty"]}),
            ),
            path("file", id()),
            field("Range", false, pattern("bytes=[0-9]{1,8}-[0-9]{0,8}")),
            field("If-Range", false, revision_schema()),
        ]),
        _ => panic!("unexpected operation {name}"),
    }
    rules
}

fn matches_rule(parameter: &Value, rule: &Value) -> bool {
    if rule.get("$ref").is_some() {
        return parameter == rule;
    }
    let Some(key) = parameter["name"].as_str() else {
        return false;
    };
    let expected = rule["name"].as_str().expect("expected parameter name");
    let matches_name = if rule["in"] == "header" {
        key.eq_ignore_ascii_case(expected)
    } else {
        key == expected
    };
    matches_name
        && ["in", "required", "schema"]
            .iter()
            .all(|field| parameter[field] == rule[field])
        && parameter
            .as_object()
            .expect("named parameter")
            .keys()
            .all(|field| {
                matches!(
                    field.as_str(),
                    "name" | "in" | "required" | "schema" | "description"
                )
            })
}

#[test]
fn each_request_has_exactly_its_declared_parameters() {
    let api = spec();
    let mut count = 0;
    for operation in operations(&api) {
        let name = operation["operationId"].as_str().expect("operation ID");
        let mut rules = request_rules(name);
        for parameter in parameters(operation) {
            let index = rules
                .iter()
                .position(|rule| matches_rule(parameter, rule))
                .unwrap_or_else(|| panic!("unexpected or duplicate {name} parameter {parameter}"));
            rules.swap_remove(index);
            count += 1;
        }
        assert_eq!(rules, Vec::<Value>::new(), "missing {name} parameter");
    }
    assert_eq!(count, 43);
}

#[test]
fn downloads_bind_the_digest_and_range_to_the_response_status() {
    let api = spec();
    let operation = operations(&api)
        .find(|operation| operation["operationId"] == "download")
        .expect("download operation");
    for status in ["200", "206"] {
        let reply = &operation["responses"][status];
        let digest = header(reply, "Repr-Digest").expect("whole file digest");
        assert_eq!(digest["required"], true);
        assert_eq!(digest["schema"], digest_schema());
        let range = header(reply, "Content-Range");
        if status == "206" {
            let rule = range.expect("partial response interval");
            assert_eq!(rule["required"], true);
            assert_eq!(
                rule["schema"],
                pattern("bytes [0-9]{1,8}-[0-9]{1,8}/[0-9]{1,8}")
            );
        } else {
            assert!(range.is_none());
            assert_eq!(
                header(reply, "Accept-Ranges"),
                Some(&json!({"required":true,"schema":{"const":"bytes"}}))
            );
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

const MAX_LIMIT_LENGTH: u16 = 200;

fn upload_rules(operation: &str, status: &str) -> Vec<(&'static str, bool, Value)> {
    let version = || (INTEROP, true, json!({"type":"integer","const":VERSION}));
    let location = || ("Location", true, json!({"type":"string"}));
    let limits = || {
        (
            "Upload-Limit",
            true,
            json!({"type":"string","maxLength":MAX_LIMIT_LENGTH}),
        )
    };
    let offset = |required| ("Upload-Offset", required, offset_schema());
    let incomplete = || ("Upload-Complete", true, json!({"const":"?0"}));
    match (operation, status) {
        ("uploadCreate", "104") => vec![version(), location(), limits(), offset(false)],
        ("uploadCreate", "201") => vec![
            location(),
            limits(),
            ("Upload-Complete", true, completion_schema()),
        ],
        ("uploadOffset", "204") => vec![offset(true), limits()],
        ("uploadAppend", "104") => vec![version(), offset(true)],
        ("uploadAppend", "201") => {
            vec![location(), ("Upload-Complete", true, json!({"const":"?1"}))]
        }
        ("uploadAppend", "204") => vec![incomplete(), offset(false)],
        ("uploadAppend", "409") => vec![incomplete(), offset(true)],
        (_, "104") => panic!("unexpected interim response for {operation}"),
        _ => Vec::new(),
    }
}

#[track_caller]
fn check_upload_fields(api: &Value, operation: &str, status: &str, reply: &Value) -> usize {
    let mut rules = upload_rules(operation, status);
    let count = rules.len();
    let headers = reply["headers"].as_object().expect("response headers");
    for (field, entry) in headers {
        if !field.eq_ignore_ascii_case("Location")
            && !field
                .split_once('-')
                .is_some_and(|(prefix, _)| prefix.eq_ignore_ascii_case("Upload"))
        {
            continue;
        }
        let index = rules
            .iter()
            .position(|(name, ..)| field.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| panic!("unexpected or duplicate {field} on {operation} {status}"));
        let (_, required, schema) = rules.swap_remove(index);
        let definition = resolve(api, entry);
        assert_eq!(
            definition["required"], required,
            "{operation} {status} {field}"
        );
        assert_eq!(definition["schema"], schema, "{operation} {status} {field}");
        assert!(
            definition
                .as_object()
                .unwrap()
                .keys()
                .all(|key| { matches!(key.as_str(), "required" | "description" | "schema") })
        );
    }
    assert!(
        rules.is_empty(),
        "missing fields on {operation} {status}: {rules:?}"
    );
    count
}

#[test]
fn upload_fields_match_each_operation_and_response_status() {
    let api = spec();
    let mut count = 0;
    for operation in operations(&api) {
        let name = operation["operationId"].as_str().unwrap();
        for (status, reply) in operation["responses"].as_object().unwrap() {
            count += check_upload_fields(&api, name, status, resolve(&api, reply));
        }
    }
    assert_eq!(count, 17);
}
