# OpenAPI operations in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Fixture run](comparison-setup.md#run) · [Operation checks](checks.md#operations) · [Migration](README.md#migration)

## Scope

Run these four tests in all three modes. The [temporary project](state-checks.md#inventory-comparisons)
compiles in two reviewed OpenAPI documents and the three current schemas.
Check the copied bytes against the recorded SHA-256 values first. Recheck
changed documents for duplicate keys before updating those values. The
decoded comparison cannot distinguish repeated keys from their last value.

Use the [previous operations](../0.1.0-draft.2/openapi.json) as the baseline.
Apply only the changes for the new version, proof and credential requirements,
nonce headers, error responses and the [remaining lifetime](README.md#inherited-rules)
of uploads. Check that the limit descriptions for creation (104 and 201)
and offset retrieval (204) name `max-age`. Compare the rest of each limit
with the previous schema. Compare all 15 operations and 66 response
entries, including defaults. Require non-empty descriptions where the wording
changes. Check the other descriptions verbatim. Check all 385 references
against embedded objects without opening files or resolving network addresses.
The reference check establishes target existence. Schema behaviour still
needs the [exchange tests](exchange-checks.md) in contract or joint mode.

On 23 December 2026 we checked the [OpenAPI 3.2.1 security requirements](https://spec.openapis.org/oas/v3.2.1.html#security-requirement-object),
[response objects](https://spec.openapis.org/oas/v3.2.1.html#response-object)
and [RFC 9449 §8](https://www.rfc-editor.org/rfc/rfc9449.html#section-8).
The test requires the exact spelling used by this draft. It does not
implement general header matching or verify a signature.

## Regression checks

Corrected 2027-01-01. The inherited operation comparison rejected the
three revised limit descriptions. With those descriptions checked separately,
all four tests passed on Windows. Nine separate changes to the three limits
failed as expected. For each limit, replace the description with unrelated
text, make the field optional and increase the maximum length in separate runs.

On 23 December 2026 all 92 previous fixture tests still passed when
`changes` accepted a missing cursor and returned a receipt instead of
a page. In the temporary project, change one compiled input at a time
after copying it. Require the corresponding Rust assertion to fail.
Restore the bytes after each run. All 15 variants failed as expected.

| Check | Separate changes |
|---|---|
| Origin and security | Add another server, split the two requirements into alternatives |
| Operations | Make the cursor optional, replace the page with a receipt, add a path, remove the token proof, drop the success nonce, add a header named `description`, replace the 401 challenge with a generic problem |
| Components | Allow zero delay, add content to the HEAD challenge |
| References | Remove a target by changing its name in a reference, add a nested ID, change the authorisation schema ID, introduce a dynamic reference |

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare the embedded `OpenAPI` operations with the approved device-profile changes.

use serde_json::{Value, json};

const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";
const VERSION: &str = "0.1.0-draft.3";

pub(super) fn document() -> Value {
    serde_json::from_str(include_str!("../../openapi.json")).expect("current OpenAPI document")
}

fn previous() -> Value {
    serde_json::from_str(include_str!("../../previous.json")).expect("prior OpenAPI document")
}

fn header(name: &str) -> Value {
    json!({"$ref": format!("#/components/headers/{name}")})
}

fn response(name: &str) -> Value {
    json!({"$ref": format!("#/components/responses/{name}")})
}

fn add_nonce(reply: &mut Value) {
    let fields = reply["headers"].as_object_mut().expect("headers");
    assert!(
        fields
            .insert("DPoP-Nonce".into(), header("nextNonce"))
            .is_none()
    );
}

fn remove_prose(object: &mut Value) {
    let description = object
        .as_object_mut()
        .expect("object")
        .remove("description");
    assert!(description.is_some_and(|text| text.as_str().is_some_and(|s| !s.trim().is_empty())));
}

fn root(mut api: Value) -> Value {
    remove_prose(&mut api["info"]);
    let object = api.as_object_mut().expect("document");
    assert!(object.remove("paths").is_some());
    assert!(object.remove("components").is_some());
    api
}

fn oauth_error(name: &str) -> Value {
    let schema = match name {
        "requestDeviceCode" => "deviceFailure",
        "exchangeDeviceCodeOrRenew" => "failure",
        "revokePairing" => "revokeFailure",
        _ => panic!("unknown OAuth operation"),
    };
    json!({
        "headers": {"Cache-Control":header("noStore"), "Pragma":header("noCache")},
        "content":{"application/json":{"schema":{
            "$ref": format!("./authorisation.json#/$defs/{schema}")
        }}}
    })
}

fn protect(operation: &mut Value) {
    let name = operation["operationId"].as_str().expect("operation ID");
    if let Some(policy) = operation.get("security") {
        assert_eq!(policy, &json!([]));
        let error = oauth_error(name);
        operation["security"] = json!([{"proof":[]}]);
        operation["responses"]["400"] = error;
        operation["responses"]["503"] = response("oauthBusy");
    } else {
        let (challenge, busy) = if name == "uploadOffset" {
            ("offsetAuthentication", "offsetBusy")
        } else {
            ("authentication", "busy")
        };
        operation["responses"]["401"] = response(challenge);
        operation["responses"]["503"] = response(busy);
    }
    for (status, reply) in operation["responses"].as_object_mut().expect("responses") {
        if status != "104" && reply.get("$ref").is_none() {
            add_nonce(reply);
        }
    }
}

fn refusals(mut prior: Value) -> Value {
    let replies = prior.as_object_mut().expect("shared replies");
    assert!(replies.remove("authorisationFailure").is_some());
    for reply in replies.values_mut() {
        add_nonce(reply);
    }
    for (kind, empty, field, target) in [
        (
            "authentication",
            "offsetAuthentication",
            "WWW-Authenticate",
            "authenticate",
        ),
        ("busy", "offsetBusy", "Retry-After", "busyDelay"),
    ] {
        let mut reply = json!({"headers": {
            "Cache-Control":header("noStore"), "DPoP-Nonce":header("nextNonce"),
            (field):header(target)
        }});
        replies.insert(empty.into(), reply.clone());
        reply["content"] = json!({"application/problem+json":{"schema":{
            "$ref":"./exchange.json#/$defs/problem",
            "properties":{"type":{"const":format!("urn:spurwerk:depot:{kind}")}}
        }}});
        replies.insert(kind.into(), reply);
    }
    let mut busy = prior["offsetBusy"].clone();
    busy["headers"]["Pragma"] = header("noCache");
    prior["oauthBusy"] = busy;
    prior
}

#[test]
fn the_only_origin_is_the_fixture_and_access_requires_both_schemes() {
    let api = root(document());
    let mut expected = root(previous());
    expected["info"]["version"] = json!(VERSION);
    expected["security"] = json!([{"installation":[], "proof":[]}]);
    assert_eq!(api, expected);
    assert_eq!(api["servers"], json!([{"url":"https://depot.invalid"}]));
    assert_eq!(api["jsonSchemaDialect"], DIALECT);
}

fn check_upload_limits(prior: &mut Value, observed: &mut Value) {
    let statuses: &[&str] = match prior["operationId"].as_str() {
        Some("uploadCreate") => &["104", "201"],
        Some("uploadOffset") => &["204"],
        _ => return,
    };
    for &status in statuses {
        if status != "204" {
            remove_prose(&mut prior["responses"][status]["headers"]["Upload-Limit"]);
        }
        let limit = &mut observed["responses"][status]["headers"]["Upload-Limit"];
        assert!(
            limit["description"]
                .as_str()
                .is_some_and(|s| s.contains("max-age"))
        );
        remove_prose(limit);
    }
}

#[test]
fn each_operation_retains_its_parameters_and_payloads() {
    let mut expected = previous();
    let mut actual = document();
    let paths = actual["paths"].as_object_mut().expect("paths");
    let mut count = 0;
    let mut statuses = 0;
    for (path, methods) in expected["paths"].as_object_mut().expect("prior paths") {
        let mut current = paths.remove(path).expect("same path");
        let operations = current.as_object_mut().expect("methods");
        for (verb, operation) in methods.as_object_mut().expect("prior methods") {
            protect(operation);
            let mut observed = operations.remove(verb).expect("same method");
            if operation.get("security").is_some() {
                remove_prose(&mut observed["responses"]["400"]);
            }
            check_upload_limits(operation, &mut observed);
            statuses += observed["responses"].as_object().expect("responses").len();
            assert_eq!(observed, *operation, "{verb} {path}");
            count += 1;
        }
        assert!(operations.is_empty(), "unexpected method on {path}");
    }
    assert!(paths.is_empty());
    assert_eq!(count, 15);
    assert_eq!(statuses, 66);
}

#[test]
fn shared_components_match_the_protected_profile() {
    let mut expected = previous()["components"].take();
    expected["securitySchemes"] = json!({
        "installation":{"type":"http","scheme":"DPoP"},
        "proof":{"type":"apiKey","name":"DPoP","in":"header"}
    });
    let headers = &mut expected["headers"];
    headers["nextNonce"] = json!({"required":true,"schema":{"$ref":"./proof.json#/$defs/nonce"}});
    headers["busyDelay"] = json!({"required":true,"schema":{"type":"integer","minimum":1}});
    headers["authenticate"] = json!({"required":true,"schema":{
        "type":"string","enum":["DPoP", "DPoP error=\"invalid_token\"",
            "DPoP error=\"invalid_dpop_proof\"", "DPoP error=\"use_dpop_nonce\""]
    }});
    expected["responses"] = refusals(expected["responses"].take());
    let mut actual = document()["components"].take();
    for name in ["installation", "proof"] {
        remove_prose(&mut actual["securitySchemes"][name]);
    }
    for name in ["nextNonce", "busyDelay", "authenticate"] {
        remove_prose(&mut actual["headers"][name]);
    }
    for name in [
        "authentication",
        "offsetAuthentication",
        "busy",
        "offsetBusy",
        "oauthBusy",
    ] {
        remove_prose(&mut actual["responses"][name]);
    }
    assert_eq!(actual, expected);
}

fn references(node: &Value, check: &impl Fn(&str)) -> usize {
    match node {
        Value::Object(object) => {
            let mut count = 0;
            for (key, value) in object {
                match key.as_str() {
                    "$ref" => {
                        check(value.as_str().expect("reference string"));
                        count += 1;
                    }
                    "$id" | "$schema" | "$dynamicRef" | "$dynamicAnchor" | "$recursiveRef"
                    | "$anchor" | "$recursiveAnchor" => panic!("unexpected scope or reference"),
                    _ => count += references(value, check),
                }
            }
            count
        }
        Value::Array(items) => items.iter().map(|item| references(item, check)).sum(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => 0,
    }
}

fn definition(schema: &Value, fragment: &str) {
    let name = fragment.strip_prefix("/$defs/").expect("local definition");
    assert!(schema["$defs"][name].is_object(), "missing {name}");
}

#[test]
fn all_references_resolve_inside_the_compiled_fixtures() {
    let mut schemas = serde_json::Map::new();
    for (name, text, count) in [
        ("exchange.json", include_str!("../../exchange.json"), 181),
        ("proof.json", include_str!("../../proof.json"), 7),
        (
            "authorisation.json",
            include_str!("../../authorisation.json"),
            21,
        ),
    ] {
        let mut schema: Value = serde_json::from_str(text).expect("schema");
        let object = schema.as_object_mut().expect("schema object");
        let id = format!("https://spurwerk.org/schemas/depot/{VERSION}/{name}");
        assert_eq!(object.remove("$id"), Some(json!(id)));
        assert_eq!(object.remove("$schema"), Some(json!(DIALECT)));
        let total = references(&schema, &|link| {
            definition(&schema, link.strip_prefix('#').expect("internal reference"));
        });
        assert_eq!(total, count, "{name}");
        schemas.insert(format!("./{name}"), schema);
    }
    let api = document();
    let total = references(&api, &|link| {
        let (file, fragment) = link.split_once('#').expect("fragment");
        if file.is_empty() {
            assert!(fragment.starts_with("/components/"));
            assert!(
                api.pointer(fragment).is_some_and(Value::is_object),
                "{link}"
            );
        } else {
            definition(schemas.get(file).expect("known file"), fragment);
        }
    });
    assert_eq!(total, 176);
}
```
