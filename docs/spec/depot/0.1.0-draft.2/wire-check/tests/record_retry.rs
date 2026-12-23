// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare decoded record requests with the embedded creation, edit and stock examples.

#[path = "record_retry/selection.rs"]
mod selection;

use std::io::{self, Write as _};
use std::time::Duration;

use serde_json::Value;

use selection::{SELECTED, Selection};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Method {
    Patch,
    Post,
}

#[derive(Clone, Copy)]
struct Request<'a> {
    selected: Selection<'a>,
    inventory: &'a str,
    method: Method,
    record: Option<&'a str>,
    operation: Option<&'a str>,
    condition: Option<&'a str>,
}

fn matches_revision(tag: Option<&str>, revision: &Value) -> bool {
    let Some(value) = tag.and_then(|s| s.strip_prefix('"')?.strip_suffix('"')) else {
        return false;
    };
    revision.as_str() == Some(value)
}

fn agrees(request: Request<'_>, body: &Value) -> bool {
    let Some(operation) = request.operation else {
        return false;
    };
    if !request.selected.matches(body)
        || body["context"]["inventory"] != request.inventory
        || body["operation"] != operation
    {
        return false;
    }
    let Some(record) = request.record else {
        return request.method == Method::Post
            && request.condition.is_none()
            && body.get("fields").is_some()
            && body.get("record").is_none()
            && body.get("revision").is_none();
    };
    let action = match (body.get("patch"), body.get("action")) {
        (Some(_), None) => Method::Patch,
        (None, Some(_)) => Method::Post,
        (None, None) | (Some(_), Some(_)) => return false,
    };
    request.method == action
        && body["record"] == record
        && matches_revision(request.condition, &body["revision"])
}

const CREATION: &str = include_str!("../../examples/create.json");

fn creation_request() -> Request<'static> {
    Request {
        selected: SELECTED,
        inventory: "sample-ho",
        method: Method::Post,
        record: None,
        operation: Some("op17"),
        condition: None,
    }
}

#[test]
fn the_collection_endpoint_accepts_only_the_confirmed_creation() {
    let request = creation_request();
    let mut body: Value = serde_json::from_str(CREATION).unwrap();
    assert!(agrees(request, &body));
    assert!(!agrees(
        Request {
            method: Method::Patch,
            ..request
        },
        &body
    ));
    for name in ["instance", "generation", "inventory", "version"] {
        let saved = body["context"][name].take();
        body["context"][name] = Value::from("other");
        assert!(!agrees(request, &body));
        body["context"][name] = saved;
    }
    for other in [
        include_str!("../../examples/edit.json"),
        include_str!("../../examples/stock.json"),
    ] {
        assert!(!agrees(request, &serde_json::from_str(other).unwrap()));
    }
}

#[derive(Clone, Copy)]
enum Access {
    Current,
    Revoked,
}

fn creation_trace(request: Request<'_>, payload: &str, body: &Value, trace: &mut String) {
    let deadline = Duration::from_hours(24);
    let before = deadline.checked_sub(Duration::from_secs(1)).unwrap();
    for generation in ["g1", "g2"] {
        for access in [Access::Current, Access::Revoked] {
            for age in [before, deadline] {
                let decision = if !agrees(request, body) {
                    'X'
                } else if matches!(access, Access::Revoked) {
                    'D'
                } else if body["context"]["generation"] != generation {
                    'R'
                } else if payload != CREATION {
                    'K'
                } else if age >= deadline {
                    'R'
                } else {
                    'C'
                };
                trace.push(decision);
            }
        }
    }
}

#[test]
fn creation_retry_matrix() -> io::Result<()> {
    let changed = CREATION.replace("\"12\"", "\"13\"");
    let padded = format!("{CREATION} ");
    let payloads = [CREATION, &changed, &padded].map(|bytes| {
        let body: Value = serde_json::from_str(bytes).unwrap();
        (bytes, body)
    });
    let [original, revised, spaced] = &payloads;
    assert_eq!(original.1["initial"]["amount"], "12");
    assert_eq!(revised.1["initial"]["amount"], "13");
    assert_eq!(original.1, spaced.1);
    let mut trace = String::new();
    for inventory in ["sample-ho", "sample-HO"] {
        for operation in [Some("op17"), None, Some("op18")] {
            for record in [None, Some("lot17")] {
                for condition in [None, Some("\"r3\"")] {
                    let request = Request {
                        inventory,
                        record,
                        operation,
                        condition,
                        ..creation_request()
                    };
                    for (payload, decoded) in &payloads {
                        creation_trace(request, payload, decoded, &mut trace);
                    }
                }
            }
        }
    }
    assert_eq!(trace.len(), 576);
    let mismatches = trace.strip_prefix("CRDDRRDDKKDDRRDDKKDDRRDD").unwrap();
    assert!(mismatches.bytes().all(|decision| decision == b'X'));
    writeln!(io::stdout().lock(), "creation-retry-v1 {trace}")
}

fn compare_conditions(request: Request<'_>, body: &Value, trace: &mut String) {
    let revision = body["revision"].as_str().expect("base revision");
    let strong = format!("\"{revision}\"");
    let weak = format!("W/{strong}");
    let list = format!("{strong}, \"r99\"");
    for condition in [
        Some(strong.as_str()),
        Some("\"r99\""),
        None,
        Some("*"),
        Some(weak.as_str()),
        Some(list.as_str()),
    ] {
        let candidate = Request {
            condition,
            ..request
        };
        trace.push(if agrees(candidate, body) { 'C' } else { 'X' });
    }
}

#[test]
fn record_retry_matrix() -> io::Result<()> {
    let mut trace = String::new();
    for (example, selected) in [
        (include_str!("../../examples/edit.json"), "vehicle-17"),
        (include_str!("../../examples/stock.json"), "lot17"),
    ] {
        let body: Value = serde_json::from_str(example).expect("embedded record change");
        for inventory in ["sample-ho", "other"] {
            for method in [Method::Patch, Method::Post] {
                for record in [selected, "other"] {
                    for operation in [Some("op17"), None, Some("op18")] {
                        let request = Request {
                            selected: SELECTED,
                            inventory,
                            method,
                            record: Some(record),
                            operation,
                            condition: None,
                        };
                        compare_conditions(request, &body, &mut trace);
                    }
                }
            }
        }
    }
    assert_eq!(trace.len(), 288);
    assert!(trace.match_indices('C').map(|(i, _)| i).eq([0, 180]));
    writeln!(io::stdout().lock(), "record-retry-v1 {trace}")
}

#[test]
fn preview_and_receipt_tags_must_identify_the_returned_revision() {
    let preview: Value = serde_json::from_str(include_str!("../../examples/record.json")).unwrap();
    let receipt: Value = serde_json::from_str(include_str!("../../examples/receipt.json")).unwrap();
    for revision in [&preview["item"]["revision"], &receipt["revision"]] {
        assert!(matches_revision(Some("\"r3\""), revision));
        for wrong in [
            None,
            Some("r3"),
            Some("\"r4\""),
            Some("W/\"r3\""),
            Some("\"r3\", \"r4\""),
            Some("*"),
        ] {
            assert!(!matches_revision(wrong, revision));
        }
    }
}

#[test]
fn a_matching_target_cannot_override_the_confirmed_context() {
    for (sample, method, record, tag) in [
        (
            include_str!("../../examples/edit.json"),
            Method::Patch,
            "vehicle-17",
            "\"r3\"",
        ),
        (
            include_str!("../../examples/stock.json"),
            Method::Post,
            "lot17",
            "\"r4\"",
        ),
    ] {
        let request = Request {
            selected: SELECTED,
            inventory: "sample-ho",
            method,
            record: Some(record),
            operation: Some("op17"),
            condition: Some(tag),
        };
        let mut body: Value = serde_json::from_str(sample).unwrap();
        assert!(agrees(request, &body));
        for (name, value) in [
            ("instance", "test-Site"),
            ("generation", "g2"),
            ("inventory", "sample-HO"),
            ("version", "0.1.0-draft.1"),
        ] {
            let field = &mut body["context"][name];
            let original = core::mem::replace(field, Value::from(value));
            assert!(!agrees(request, &body), "accepted changed {name}");
            if name == "inventory" {
                assert!(!agrees(
                    Request {
                        inventory: value,
                        ..request
                    },
                    &body
                ));
            }
            body["context"][name] = original;
        }
    }
}

#[test]
fn identifiers_and_tags_are_case_sensitive() {
    let body: Value = serde_json::from_str(include_str!("../../examples/edit.json")).unwrap();
    let request = Request {
        selected: SELECTED,
        inventory: "sample-ho",
        method: Method::Patch,
        record: Some("vehicle-17"),
        operation: Some("op17"),
        condition: Some("\"r3\""),
    };
    assert!(agrees(request, &body));
    for wrong in [
        Request {
            inventory: "sample-HO",
            ..request
        },
        Request {
            record: Some("Vehicle-17"),
            ..request
        },
        Request {
            operation: Some("OP17"),
            ..request
        },
        Request {
            condition: Some("\"R3\""),
            ..request
        },
        Request {
            condition: Some("r3"),
            ..request
        },
    ] {
        assert!(!agrees(wrong, &body));
    }
}
