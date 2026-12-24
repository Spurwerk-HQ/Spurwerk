# From a record request to its receipt

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Request](raw-writes.md) · [Receipt](raw-receipts.md) · [Reproduction](comparison-setup.md#run)

## Binding the two checks

Run these nine cases in the same record target as the request reader.
Given one confirmed selection, the request metadata, the intended kind
and the original bytes, call `writes::check`. Failure yields no pending
expectation. On success retain that expectation for this request only.
It borrows the confirmed identifiers. No request JSON tree survives.
The caller cannot supply a second target or mark a move as a split.

Before processing the response select the direct route or the operation
lookup using the outstanding request. Call `review` with the current access check, that
route, the actual status, the parsed strong ETag and the receipt bytes. A new
revision can differ from the request precondition. Require equality
between the returned revision and the response tag. Both paths use
the same generation, operation and record kind. For a creation the
server assigns the primary ID. A split keeps the original lot and
requires one distinct new ID. An allocation, move or archive keeps
only the original ID.

An archive request contains no kind. For each of the three writable
kinds, test all five response kinds on both routes. A location or
custom field definition cannot form a pending write.

Exercise a second selection with different instance, inventory,
generation, operation and record IDs. The examples are independent.
A matching body cannot establish which pairing sent it or prove
that a particular transmission produced the callback. Require the
[separate dispatch checks](dispatch-cases.md) and field permissions
before changing local state. No queue entry is settled by this trial.

## Record access

Corrected 2026-12-24. The previous comparison checked an assigned ID
but discarded it before the [separate target test](../0.1.0-draft.2/checks.md#receipt-target-comparison).
Pass the actual decoded ID, the confirmed service, inventory, generation
and kind to the current access check. A reply is eligible for review
only if both the member and the installation can read each target.
Check the original lot first. Stop on denial. Only then check the new
lot. A missing, repeated or invalid ID, a stale context or a trailing
value must cause rejection without an access query.

Compare the three writable kinds and a split with the corresponding
24 Depot outcome decisions, once for a direct response and once for a
lookup. These 48 client decisions use one service result. There is no
separate service trace for direct writes.

For each, deny neither ID, the original ID or the other ID in turn.
Each pair tests a member restriction followed by an installation
restriction. An unrelated denial must leave a single record visible.
The inherited comparison retains the two read-only kinds. The new
comparison omits them because they cannot produce a pending write.

Separately, use an escaped primary ID assigned on creation and vary
both grants between reviews. Changing a grant cannot reuse an earlier
decision. The caller supplies the current pairing and a consistent view
of rights for one review. This trial uses synthetic grants and does not
test transaction isolation or connect to a service.

Checked [RFC 9110 §8.8.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.8.3.2)
and [RFC 7493 §2.3](https://www.rfc-editor.org/rfc/rfc7493.html#section-2.3)
on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match the receipt to one validated synthetic write without a second request description.

use serde_json::{Value, json};

use super::super::writes::{Grant, Route, check};
use super::{ARTICLE, EDIT, Kind, STOCK, article, edit, stock};
use crate::{CREATION, creation_request};

const TAG: &str = r#""result""#;

fn receipt() -> Value {
    let mut body: Value =
        serde_json::from_str(include_str!("../../examples/receipt.json")).unwrap();
    body["revision"] = "result".into();
    body
}

#[test]
fn the_request_selects_the_creation_route_and_kind() {
    for (request, kind, bytes, name) in [
        (article(), Kind::Article, ARTICLE, "article"),
        (creation_request(), Kind::Lot, CREATION, "lot"),
    ] {
        let expected = check(request, kind, bytes.as_bytes()).unwrap();
        let mut reply = receipt();
        reply["operation"] = request.operation.unwrap().into();
        reply["kind"] = name.into();
        reply["record"] = "assigned".into();
        let body = serde_json::to_vec(&reply).unwrap();
        reply["kind"] = "object".into();
        let wrong = serde_json::to_vec(&reply).unwrap();
        for (route, status, other) in [(Route::Direct, 201, 200), (Route::Outcome, 200, 201)] {
            assert!(expected.review(|_, _, _| Grant::Both, route, status, TAG, &body));
            assert!(!expected.review(|_, _, _| Grant::Both, route, other, TAG, &body));
            assert!(!expected.review(|_, _, _| Grant::Both, route, status, TAG, &wrong));
        }
    }
}

#[test]
fn a_new_revision_cannot_substitute_another_edit() {
    let expected = check(edit(), Kind::Object, EDIT.as_bytes()).unwrap();
    let mut reply = receipt();
    for route in [Route::Direct, Route::Outcome] {
        let body = serde_json::to_vec(&reply).unwrap();
        assert!(expected.review(|_, _, _| Grant::Both, route, 200, TAG, &body));
        assert!(!expected.review(
            |_, _, _| Grant::Both,
            route,
            200,
            edit().condition.unwrap(),
            &body
        ));
        for key in ["record", "operation", "kind"] {
            let saved = reply[key].take();
            reply[key] = "other".into();
            assert!(!expected.review(
                |_, _, _| Grant::Both,
                route,
                200,
                TAG,
                &serde_json::to_vec(&reply).unwrap()
            ));
            reply[key] = saved;
        }
    }
}

#[test]
fn only_the_validated_split_requires_a_new_lot() {
    let mut change: Value = serde_json::from_str(STOCK).unwrap();
    let mut reply = receipt();
    reply["record"] = "lot17".into();
    reply["kind"] = "lot".into();
    let single = serde_json::to_vec(&reply).unwrap();
    reply["created"] = "lot18".into();
    let both = serde_json::to_vec(&reply).unwrap();
    reply["created"] = "lot17".into();
    let same = serde_json::to_vec(&reply).unwrap();
    let quantity = json!({"unit":"piece","amount":"1"});
    for (action, split) in [
        (change["action"].take(), false),
        (json!("archive"), false),
        (json!({"allocateTo":"project","quantity":quantity}), false),
        (json!({"split":quantity}), true),
    ] {
        change["action"] = action;
        let bytes = serde_json::to_vec(&change).unwrap();
        let expected = check(stock(), Kind::Lot, &bytes).unwrap();
        for route in [Route::Direct, Route::Outcome] {
            assert_eq!(
                expected.review(|_, _, _| Grant::Both, route, 200, TAG, &single),
                !split
            );
            assert_eq!(
                expected.review(|_, _, _| Grant::Both, route, 200, TAG, &both),
                split
            );
            assert!(!expected.review(|_, _, _| Grant::Both, route, 200, TAG, &same));
        }
    }
}

#[test]
fn a_second_selection_uses_its_own_identifiers() {
    let mut request = edit();
    request.selected.instance = "site-b";
    request.selected.inventory = "inventory-b";
    request.inventory = "inventory-b";
    request.selected.generation = "g2";
    request.operation = Some("op-b");
    request.record = Some("vehicle-b");
    let mut change: Value = serde_json::from_str(EDIT).unwrap();
    let mut reply = receipt();
    for body in [&mut change, &mut reply] {
        body["context"]["instance"] = "site-b".into();
        body["context"]["inventory"] = "inventory-b".into();
        body["context"]["generation"] = "g2".into();
        body["operation"] = "op-b".into();
        body["record"] = "vehicle-b".into();
    }
    let bytes = serde_json::to_vec(&change).unwrap();
    let expected = check(request, Kind::Object, &bytes).unwrap();
    let original = receipt();
    for key in ["instance", "inventory", "generation"] {
        let saved = reply["context"][key].take();
        reply["context"][key] = original["context"][key].clone();
        assert!(!expected.review(
            |_, _, _| Grant::Both,
            Route::Outcome,
            200,
            TAG,
            &serde_json::to_vec(&reply).unwrap()
        ));
        reply["context"][key] = saved;
    }
    let mut observed = false;
    assert!(expected.review(
        |context, kind, id| {
            assert_eq!(context.instance, "site-b");
            assert_eq!(context.inventory, "inventory-b");
            assert_eq!(context.generation, "g2");
            assert!(kind == Kind::Object);
            assert_eq!(id.0, "vehicle-b");
            observed = true;
            Grant::Both
        },
        Route::Outcome,
        200,
        TAG,
        &serde_json::to_vec(&reply).unwrap()
    ));
    assert!(observed);
}

#[test]
fn an_invalid_change_never_produces_an_expectation() {
    let repeated = EDIT.replacen('{', r#"{"oper\u0061tion":"op17","#, 1);
    let stale = EDIT.replace("r3", "r2");
    let invalid = EDIT.replace("notes", "purchase");
    for bytes in [repeated, stale, invalid] {
        assert!(check(edit(), Kind::Object, bytes.as_bytes()).is_none());
    }
    let mut request = edit();
    request.operation = None;
    assert!(check(request, Kind::Object, EDIT.as_bytes()).is_none());
}

#[test]
fn an_archive_uses_the_confirmed_kind_absent_from_the_request_body() {
    let mut change: Value = serde_json::from_str(STOCK).unwrap();
    change["record"] = "record-42".into();
    change["action"] = "archive".into();
    assert!(change.get("kind").is_none());
    let bytes = serde_json::to_vec(&change).unwrap();
    let request = crate::Request {
        record: Some("record-42"),
        ..stock()
    };
    let mut reply = receipt();
    reply["record"] = "record-42".into();
    let kinds = [
        (Kind::Article, "article"),
        (Kind::Object, "object"),
        (Kind::Lot, "lot"),
        (Kind::Location, "location"),
        (Kind::Definition, "definition"),
    ];
    for selected in [Kind::Article, Kind::Object, Kind::Lot] {
        let expected = check(request, selected, &bytes).unwrap();
        for (returned, name) in kinds {
            reply["kind"] = name.into();
            let body = serde_json::to_vec(&reply).unwrap();
            for route in [Route::Direct, Route::Outcome] {
                assert_eq!(
                    expected.review(|_, _, _| Grant::Both, route, 200, TAG, &body),
                    selected == returned
                );
            }
        }
    }
    for kind in [Kind::Definition, Kind::Location] {
        assert!(check(request, kind, &bytes).is_none());
    }
}

fn decisions(kind: Kind, name: &str, action: Value, created: Option<&str>, route: Route) -> String {
    let mut request: Value = serde_json::from_str(STOCK).unwrap();
    request["action"] = action;
    let pending = check(stock(), kind, &serde_json::to_vec(&request).unwrap()).unwrap();
    let mut reply = receipt();
    reply["kind"] = name.into();
    reply["record"] = "lot17".into();
    if let Some(id) = created {
        reply["created"] = id.into();
    }
    let body = reply.to_string().replace("lot18", r"lot\u00318");
    let mut trace = String::new();
    for blocked in [None, Some("lot17"), Some("lot18")] {
        for denial in [Grant::MemberDenied, Grant::InstallationDenied] {
            let mut observed = Vec::new();
            let accepted = pending.review(
                |context, actual, id| {
                    assert_eq!(context.instance, "test-site");
                    assert_eq!(context.inventory, "sample-ho");
                    assert_eq!(context.generation, "g1");
                    assert!(actual == kind);
                    observed.push(id.0.to_owned());
                    if blocked == Some(id.0) {
                        denial
                    } else {
                        Grant::Both
                    }
                },
                route,
                200,
                TAG,
                body.as_bytes(),
            );
            if created.is_some() && blocked != Some("lot17") {
                assert_eq!(observed, ["lot17", "lot18"]);
            } else {
                assert_eq!(observed, ["lot17"]);
            }
            trace.push(if accepted { 'C' } else { 'D' });
        }
    }
    trace
}

#[test]
fn receipt_access() -> std::io::Result<()> {
    use std::io::Write as _;

    let mut trace = String::new();
    for route in [Route::Direct, Route::Outcome] {
        for (kind, name) in [
            (Kind::Article, "article"),
            (Kind::Object, "object"),
            (Kind::Lot, "lot"),
        ] {
            trace.push_str(&decisions(kind, name, json!("archive"), None, route));
        }
        let split = json!({"split":{"unit":"piece","amount":"1"}});
        trace.push_str(&decisions(Kind::Lot, "lot", split, Some("lot18"), route));
    }
    assert_eq!(trace, ("CCDDCC".repeat(3) + "CCDDDD").repeat(2));
    writeln!(std::io::stdout().lock(), "receipt-access-v1 {trace}")
}

#[test]
fn check_the_assigned_primary_id_again_for_every_reply() {
    let pending = check(article(), Kind::Article, ARTICLE.as_bytes()).unwrap();
    let mut reply = receipt();
    reply["kind"] = "article".into();
    reply["operation"] = article().operation.unwrap().into();
    reply["record"] = "allocated-A".into();
    let bytes = reply
        .to_string()
        .replace("allocated-A", r"allocated-\u0041");
    for (route, status) in [(Route::Direct, 201), (Route::Outcome, 200)] {
        for grant in [
            Grant::Both,
            Grant::InstallationDenied,
            Grant::MemberDenied,
            Grant::BothDenied,
            Grant::Both,
        ] {
            let mut calls = 0;
            let accepted = pending.review(
                |_, kind, id| {
                    calls += 1;
                    assert!(kind == Kind::Article);
                    assert_eq!(id.0, "allocated-A");
                    grant
                },
                route,
                status,
                TAG,
                bytes.as_bytes(),
            );
            assert_eq!(calls, 1);
            assert_eq!(accepted, grant == Grant::Both);
        }
    }
}

#[test]
fn malformed_or_unrelated_receipts_never_request_access() {
    let mut change: Value = serde_json::from_str(STOCK).unwrap();
    change["action"] = json!({"split":{"unit":"piece","amount":"1"}});
    let pending = check(stock(), Kind::Lot, &serde_json::to_vec(&change).unwrap()).unwrap();
    let mut reply = receipt();
    reply["record"] = "lot17".into();
    reply["kind"] = "lot".into();
    reply["created"] = "lot18".into();
    let body = reply.to_string();
    reply.as_object_mut().unwrap().remove("created");
    for invalid in [
        reply.to_string(),
        format!("{body} false"),
        format!("{body} {{}}"),
        body.replace("lot18", r"lot\u00317"),
        body.replace("lot18", "lot.18"),
        body.replace("lot17", "lot16"),
        body.replace("op17", "op99"),
        body.replace("g1", "g2"),
        body.replacen('{', r#"{"cr\u0065ated":"lot19","#, 1),
    ] {
        assert_ne!(body, invalid);
        for route in [Route::Direct, Route::Outcome] {
            assert!(!pending.review(
                |_, _, _| panic!("premature access"),
                route,
                200,
                TAG,
                invalid.as_bytes()
            ));
        }
    }
}
```
