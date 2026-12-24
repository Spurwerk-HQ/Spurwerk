# Record write fixtures in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Read envelopes](raw-reads.md) · [Run the checks](comparison-setup.md#run)

Use the projected article, lot, edit and stock examples to check
[write requests](raw-writes.md). Insert the technical counts as raw
tokens so the fixture generator cannot normalise their spelling.
Exercise both allowed and rejected cases before evaluating permissions.
The synthetic requests make no reservation and change no inventory.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exercise synthetic changes at the byte boundary before grant checks.

use serde_json::{Value, json};

use super::super::Kind;
use super::writes::valid;
use crate::{CREATION, Method, Request, creation_request};

const EDIT: &str = include_str!("../../examples/edit.json");
const STOCK: &str = include_str!("../../examples/stock.json");
const ARTICLE: &str = include_str!("../../current/create.json");

fn edit() -> Request<'static> {
    Request {
        method: Method::Patch,
        record: Some(super::TARGET),
        condition: super::TAG,
        ..creation_request()
    }
}

fn stock() -> Request<'static> {
    Request {
        record: Some("lot17"),
        condition: Some("\"r4\""),
        ..creation_request()
    }
}

fn article() -> Request<'static> {
    Request {
        operation: Some("op42"),
        ..creation_request()
    }
}

fn changes() -> [(Request<'static>, Kind, &'static str, &'static str); 2] {
    [
        (article(), Kind::Article, ARTICLE, "fields"),
        (edit(), Kind::Object, EDIT, "patch"),
    ]
}

fn accepts(request: Request<'_>, kind: Kind, body: &Value) -> bool {
    valid(
        request,
        kind,
        &serde_json::to_vec(body).expect("fixture bytes"),
    )
}

#[test]
fn require_original_context_and_closed_envelopes() {
    for (request, kind, source) in [
        (article(), Kind::Article, ARTICLE),
        (creation_request(), Kind::Lot, CREATION),
        (edit(), Kind::Object, EDIT),
        (stock(), Kind::Lot, STOCK),
    ] {
        assert!(valid(request, kind, source.as_bytes()));
        let mut body = super::sample(source).0;
        for key in ["generation", "extra"] {
            body["context"][key] = json!("other");
            assert!(!accepts(request, kind, &body));
            body = super::sample(source).0;
        }
        body["archived"] = json!(true);
        assert!(!accepts(request, kind, &body));
        let duplicate = source.replacen('{', r#"{"oper\u0061tion":"other","#, 1);
        assert!(!valid(request, kind, duplicate.as_bytes()));
        assert!(!valid(
            request,
            kind,
            format!("{source}{}", " ".repeat(1 << 20)).as_bytes()
        ));
    }
}

#[test]
fn reject_disagreement_and_invalid_matching_identifiers() {
    for request in [
        Request {
            record: Some("vehicle-18"),
            ..edit()
        },
        Request {
            condition: Some("W/\"r3\""),
            ..edit()
        },
        Request {
            method: Method::Post,
            ..edit()
        },
        Request {
            operation: Some("other"),
            ..edit()
        },
        Request {
            inventory: "another",
            ..edit()
        },
    ] {
        assert!(!valid(request, Kind::Object, EDIT.as_bytes()));
    }
    for (key, request) in [
        (
            "operation",
            Request {
                operation: Some("bad/id"),
                ..edit()
            },
        ),
        (
            "revision",
            Request {
                condition: Some("\"bad/id\""),
                ..edit()
            },
        ),
        (
            "record",
            Request {
                record: Some("bad/id"),
                ..edit()
            },
        ),
    ] {
        let mut body = super::sample(EDIT).0;
        body[key] = json!("bad/id");
        assert!(!accepts(request, Kind::Object, &body));
    }
}

#[test]
fn keep_read_projections_out_of_changes_even_on_clear() {
    for (name, value) in [
        ("purchase", json!({"dealer":"Test"})),
        ("warranty", json!({"provider":"Test"})),
        ("receipts", json!(["doc"])),
        ("warrantyFiles", json!(["doc"])),
        ("available", json!({"amount":"2","unit":"piece"})),
        ("balance", json!({"amount":"2","unit":"piece"})),
        ("locationId", json!("box17")),
        ("parentId", json!("box17")),
        ("definitionVersion", json!("v7")),
        ("valueType", json!("text")),
        (
            "movements",
            json!([{"from":"a","to":"b","quantity":{"amount":"1","unit":"piece"}}]),
        ),
        ("placements", json!([])),
        ("cv", json!(3)),
    ] {
        for (request, kind, source, group) in changes() {
            let mut body = super::sample(source).0;
            body[group][name] = value.clone();
            assert!(!accepts(request, kind, &body), "{name}");
            body[group][name] = Value::Null;
            assert!(!accepts(request, kind, &body), "{name}");
        }
    }
}

#[test]
fn bind_the_intended_kind_and_require_a_name_on_creation() {
    for (request, kind, source, group) in changes() {
        let mut body = super::sample(source).0;
        assert!(!accepts(request, Kind::Lot, &body));
        for (tag, other) in [
            ("definition", Kind::Definition),
            ("location", Kind::Location),
        ] {
            body["kind"] = json!(tag);
            assert!(!accepts(request, other, &body));
        }
        body = super::sample(source).0;
        body[group] = json!({});
        assert!(!accepts(request, kind, &body));
        body[group] = json!({"notes":"Test"});
        assert_eq!(
            accepts(request, kind, &body),
            request.method == Method::Patch
        );
        body[group] = json!({"name":"Test","notes":null});
        assert_eq!(
            accepts(request, kind, &body),
            request.method == Method::Patch
        );
        body[group]["name"] = Value::Null;
        assert!(!accepts(request, kind, &body));
    }
}

#[test]
fn require_exact_equipment_tokens_on_creation_and_edit() {
    for (request, kind, source, group) in changes() {
        for key in ["axles", "bogies", "tractionTyres"] {
            let mut body = super::sample(source).0;
            body[group]["technical"] = json!({key:255});
            let original = body.to_string();
            assert!(valid(request, kind, original.as_bytes()));
            for token in [
                "0",
                "1",
                "2",
                "2.0",
                "2e0",
                "-0",
                "02",
                "\"2\"",
                "1.999999999999999999",
                "256",
            ] {
                let bytes = original.replace("255", token);
                let expected = matches!(token, "1" | "2") || (token == "0" && key != "axles");
                assert_eq!(
                    valid(request, kind, bytes.as_bytes()),
                    expected,
                    "{key} {token}"
                );
            }
        }
    }
}

#[test]
fn validate_nested_values_before_checking_grants() {
    for (request, kind, source, group) in changes() {
        let mut allowed = super::sample(source).0;
        allowed[group] = json!({
            "name":"Test","technical":{"decoder":"D"},
            "maintenance":[{"entryId":"m","day":"2024-02-29","work":"Test"}],
            "custom":[{"definition":"fan","version":"v7","value":"1.125"}],
            "documents":[{"fileId":"doc","caption":"Diagram"}]
        });
        assert!(accepts(request, kind, &allowed));
        for (key, value) in [
            ("technical", json!({"decoder":"D","cv":1})),
            (
                "maintenance",
                json!([{"entryId":"m","day":"2025-02-29","work":"Test"}]),
            ),
            (
                "custom",
                json!([{"definition":"unknown","version":"v1","value":"1"}]),
            ),
            ("documents", json!([])),
        ] {
            let mut body = super::sample(source).0;
            body[group][key] = value;
            assert!(!accepts(request, kind, &body), "{key}");
        }
    }
}

#[test]
fn reserve_initial_quantities_for_new_lots_and_exclude_equipment() {
    let mut lot = super::sample(CREATION).0;
    let mut item = super::sample(ARTICLE).0;
    item["initial"] = lot["initial"].take();
    assert!(!accepts(article(), Kind::Article, &item));
    for initial in [
        Value::Null,
        json!({"amount":"0","unit":"piece"}),
        json!({"amount":"1.5","unit":"piece"}),
    ] {
        lot["initial"] = initial;
        assert!(!accepts(creation_request(), Kind::Lot, &lot));
    }
    lot.as_object_mut().expect("lot").remove("initial");
    assert!(!accepts(creation_request(), Kind::Lot, &lot));
    for (request, source, group) in [
        (creation_request(), CREATION, "fields"),
        (edit(), EDIT, "patch"),
    ] {
        for (key, value) in [
            ("technical", json!({"axles":2})),
            ("dimensions", Value::Null),
        ] {
            let mut body = super::sample(source).0;
            body["kind"] = json!("lot");
            assert!(accepts(request, Kind::Lot, &body));
            body[group][key] = value;
            assert!(!accepts(request, Kind::Lot, &body));
        }
    }
}

#[test]
fn require_one_closed_stock_action_with_a_positive_quantity_where_needed() {
    let mut body = super::sample(STOCK).0;
    let qty = json!({"amount":"0.001","unit":"m"});
    for action in [
        json!("archive"),
        json!({"split":qty}),
        json!({"allocateTo":"project","quantity":qty}),
        json!({"moveTo":"shelf","from":"box","quantity":qty}),
    ] {
        body["action"] = action;
        assert!(accepts(stock(), Kind::Lot, &body));
    }
    for action in [
        json!("delete"),
        json!({"archive":true}),
        json!({"moveTo":"shelf","quantity":qty}),
        json!({"moveTo":"shelf","from":"bad/id","quantity":qty}),
        json!({"allocateTo":"bad/id","quantity":qty}),
        json!({"allocateTo":"project","quantity":qty,"split":qty}),
    ] {
        body["action"] = action;
        assert!(!accepts(stock(), Kind::Lot, &body));
    }
    for invalid in [
        json!({"amount":"0.000","unit":"mm"}),
        json!({"amount":"0.5","unit":"piece"}),
    ] {
        for action in [
            json!({"split":invalid}),
            json!({"allocateTo":"project","quantity":invalid}),
            json!({"moveTo":"shelf","from":"box","quantity":invalid}),
        ] {
            body["action"] = action;
            assert!(!accepts(stock(), Kind::Lot, &body));
        }
    }
    body["action"] = json!({"split":qty});
    assert!(!accepts(stock(), Kind::Object, &body));
}
```
