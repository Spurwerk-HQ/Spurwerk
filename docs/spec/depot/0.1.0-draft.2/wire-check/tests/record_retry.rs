// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare decoded record requests with the embedded edit and stock examples.

#[path = "record_retry/selection.rs"]
mod selection;

use std::io::{self, Write as _};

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
    record: &'a str,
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
    let action = match (body.get("patch"), body.get("action")) {
        (Some(_), None) => Method::Patch,
        (None, Some(_)) => Method::Post,
        (None, None) | (Some(_), Some(_)) => return false,
    };
    let Some(operation) = request.operation else {
        return false;
    };
    request.selected.matches(body)
        && request.method == action
        && body["context"]["inventory"] == request.inventory
        && body["record"] == request.record
        && body["operation"] == operation
        && matches_revision(request.condition, &body["revision"])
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
                            record,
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
            record,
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
        record: "vehicle-17",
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
            record: "Vehicle-17",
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
