# Inventory read envelopes in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the fixtures](comparison-setup.md#run) · [Examples and schema checks](exchange-checks.md) · [Page recovery](../0.1.0-draft.2/pages-trial.md)

The [write checks](raw-writes.md) share the byte reader, context
shape and field checks in the temporary record module. The same target
includes [receipt checks](write-receipts.md) and their shared reader.

## Read one response

Use only the projected synthetic examples and their local variations.
Check HTTP 200 and pass the entire body through the [bounded JSON reader](../0.1.0-draft.2/wire-check/src/wire.rs)
before building the test tree. This catches equivalent escaped names
before one value can overwrite another. The size limit includes whitespace.

Select the envelope from the outstanding request. Require a matching
inventory and generation. For a preview, match the requested record and
its strong ETag. For a page, supply the fixed snapshot watermark when
applicable and the markers already visited, including the current cursor.
Require an explicit null at the end. An idle refresh can return an
unchanged watermark. Only a complete page can extend the trial's record
namespace or return markers. Check the [identifier grammar](identifiers.md)
on both paths.

The [joint run](comparison-suite.md) separately checks the schema of
each projected example, including nested fields and category constraints.
After checking the envelope, check [nested fields](read-fields.md) and
the decoded value rules before changing the selection. The [eight
field tests](read-cases.md) exercise both paths. The [sequence trial](page-batch.md)
checks access, dispatch, budget and durability before advancing.
External inputs still require bounded field decoding and fuzz coverage.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check record envelopes and bind synthetic read replies to their request.

#[path = "clearance.rs"]
mod clearance;
#[path = "identifier.rs"]
mod identifier;
#[path = "page_batch.rs"]
mod page_batch;
#[path = "read_cases.rs"]
mod read_cases;
#[path = "read_fields.rs"]
mod read_fields;
#[path = "receipt_fields.rs"]
mod receipt_fields;
#[path = "scalar.rs"]
mod scalar;
#[path = "upload.rs"]
mod upload;
#[path = "wire.rs"]
mod wire;
#[path = "write_cases.rs"]
mod write_cases;
#[path = "writes.rs"]
mod writes;

use serde_json::{Value, json};

use super::super::matches_revision;
use super::{ReadSet, RecordId, SELECTED};
use crate::{custom_grants, review};

const OK: u16 = 200;
const PAGE_LIMIT: usize = 100;
const RECORD: &str = include_str!("../../examples/record.json");
const PAGE: &str = include_str!("../../examples/page.json");
const TARGET: &str = "vehicle-17";
const TAG: Option<&str> = Some("\"r3\"");

#[derive(Debug, Eq, PartialEq)]
struct Markers<'a> {
    next: Option<&'a str>,
    after: &'a str,
}

struct Reply(Value);

fn id(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| identifier::valid_id(text))
}

fn closed<const N: usize>(value: &Value, names: [&str; N]) -> bool {
    value
        .as_object()
        .is_some_and(|map| map.len() == N && names.iter().all(|name| map.contains_key(*name)))
}

fn item_envelope(item: &Value) -> bool {
    let Some(archived) = item["archived"].as_bool() else {
        return false;
    };
    let fields = item.get("fields");
    let operation = item.get("operation");
    item.as_object().is_some_and(|map| {
        map.keys().all(|key| {
            matches!(
                key.as_str(),
                "archived" | "kind" | "record" | "revision" | "operation" | "fields"
            )
        })
    }) && id(&item["record"]).is_some()
        && id(&item["revision"]).is_some()
        && operation.is_none_or(|value| id(value).is_some())
        && fields.is_none_or(|value| !archived && read_fields::valid(item, value))
}

fn decode(body: &[u8]) -> Option<Value> {
    wire::check(body).ok()?;
    serde_json::from_slice(body).ok()
}

fn closed_context(body: &Value) -> bool {
    let context = &body["context"];
    closed(context, ["version", "instance", "inventory", "generation"])
        && ["instance", "inventory", "generation"]
            .iter()
            .all(|key| id(&context[*key]).is_some())
}

impl Reply {
    fn decode(status: u16, body: &[u8]) -> Option<Self> {
        if status != OK {
            return None;
        }
        decode(body).map(Self)
    }

    fn envelope<const N: usize>(&self, names: [&str; N]) -> bool {
        closed(&self.0, names) && closed_context(&self.0)
    }

    fn preview<'a>(&'a self, reads: &mut ReadSet<'a>, target: &str, tag: Option<&str>) -> bool {
        let item = &self.0["item"];
        self.envelope(["context", "item"])
            && item_envelope(item)
            && matches_revision(tag, &item["revision"])
            && review::accepts(&self.0, custom_grants::SELECTED)
            && reads.preview(&self.0, RecordId(target))
    }

    fn page<'a>(
        &'a self,
        reads: &mut ReadSet<'a>,
        fixed: Option<&str>,
        visited: &[&str],
    ) -> Option<Markers<'a>> {
        let markers = self.markers(fixed, visited)?;
        reads.page(&self.0).then_some(markers)
    }

    fn markers(&self, fixed: Option<&str>, visited: &[&str]) -> Option<Markers<'_>> {
        let items = self.0["items"].as_array()?;
        let after = id(&self.0["changesAfter"])?;
        let marker = self.0.get("next")?;
        let next = if marker.is_null() {
            None
        } else {
            Some(id(marker)?)
        };
        if !self.envelope(["context", "items", "next", "changesAfter"])
            || items.len() > PAGE_LIMIT
            || fixed.is_some_and(|expected| after != expected)
            || next.is_some_and(|marker| visited.contains(&marker))
            || !items.iter().all(item_envelope)
            || !review::accepts(&self.0, custom_grants::SELECTED)
        {
            return None;
        }
        Some(Markers { next, after })
    }
}

fn sample(source: &str) -> Reply {
    Reply::decode(OK, source.as_bytes()).unwrap()
}

fn changed(body: &Value) -> Reply {
    Reply::decode(OK, &serde_json::to_vec(body).unwrap()).unwrap()
}

fn rejected_preview(reply: &Reply, target: &str, tag: Option<&str>) {
    let mut reads = ReadSet::new(SELECTED);
    assert!(!reply.preview(&mut reads, target, tag));
    assert!(reads.known.is_empty());
}

fn rejected_page(reply: &Reply) {
    let mut reads = ReadSet::new(SELECTED);
    assert_eq!(reply.page(&mut reads, Some("cursor9"), &["seen"]), None);
    assert!(reads.known.is_empty());
}

#[test]
fn projected_reads_match_the_selected_record_or_page() {
    for (fixture, target) in [
        (RECORD, TARGET),
        (include_str!("../../examples/cleared.json"), TARGET),
        (include_str!("../../examples/read-private.json"), TARGET),
        (include_str!("../../examples/placements.json"), "lot-9"),
        (include_str!("../../examples/wagon.json"), "wagon-1"),
    ] {
        let reply = sample(fixture);
        assert!(reply.preview(&mut ReadSet::new(SELECTED), target, TAG));
        rejected_page(&reply);
    }
    for fixture in [PAGE, include_str!("../../examples/mixed-history.json")] {
        let reply = sample(fixture);
        assert_eq!(
            reply.page(&mut ReadSet::new(SELECTED), None, &[]),
            Some(Markers {
                next: None,
                after: "cursor9"
            })
        );
        rejected_preview(&reply, TARGET, TAG);
    }
}

#[test]
fn refuse_overwrites_and_trailing_bytes_before_selecting_a_record() {
    for fixture in [RECORD, PAGE] {
        assert!(Reply::decode(206, fixture.as_bytes()).is_none());
        for body in [
            fixture.replace(r#""context":"#, r#""con\u0074ext":{},"context":"#),
            fixture.replace(r#""revision":"#, r#""revision":"old","revisi\u006fn":"#),
            format!("{fixture} null"),
            format!("{fixture}{}", " ".repeat((1 << 20) + 1 - fixture.len())),
        ] {
            assert!(Reply::decode(OK, body.as_bytes()).is_none());
        }
    }
}

#[test]
fn previews_require_target_and_exact_strong_tag() {
    let reply = sample(RECORD);
    rejected_preview(&reply, "other", TAG);
    for tag in [None, Some("r3"), Some("\"r2\""), Some("W/\"r3\"")] {
        rejected_preview(&reply, TARGET, tag);
    }
    let mut body = reply.0;
    body["item"]["revision"] = json!("r 3");
    rejected_preview(&changed(&body), TARGET, Some("\"r 3\""));
    rejected_preview(
        &sample(include_str!("../../examples/deny-archive-fields.json")),
        TARGET,
        TAG,
    );
}

#[test]
fn context_and_envelope_are_closed_for_both_roles() {
    for fixture in [PAGE, RECORD] {
        for pointer in [
            "/context/version",
            "/context/generation",
            "/context/inventory",
            "/context/instance",
        ] {
            let mut body = sample(fixture).0;
            *body.pointer_mut(pointer).unwrap() = json!("other");
            let reply = changed(&body);
            rejected_preview(&reply, TARGET, TAG);
            rejected_page(&reply);
        }
        let mut extra = sample(fixture).0;
        extra["context"]["extra"] = json!(false);
        let mut mixed = sample(fixture).0;
        mixed[if fixture == RECORD { "items" } else { "item" }] = Value::Null;
        for body in [extra, mixed] {
            let reply = changed(&body);
            rejected_preview(&reply, TARGET, TAG);
            rejected_page(&reply);
        }
    }
}

#[test]
fn identifiers_and_archive_rules_apply_to_the_last_item_too() {
    let mut live = sample(PAGE).0;
    live["items"][0]["archived"] = json!(false);
    live["items"][0]["operation"] = json!("op17");
    assert!(
        changed(&live)
            .page(&mut ReadSet::new(SELECTED), None, &[])
            .is_some()
    );
    for fields in [json!({}), json!([]), Value::Null] {
        live["items"][0]["fields"] = fields;
        rejected_page(&changed(&live));
    }
    for (field, invalid) in [
        ("revision", json!("")),
        ("record", json!("a".repeat(65))),
        ("operation", Value::Null),
        ("operation", json!("?")),
        ("archived", json!(1)),
        ("extra", Value::Null),
        ("fields", json!({"name":"archived"})),
        ("kind", json!("other")),
    ] {
        let mut body = sample(PAGE).0;
        let mut last = body["items"][0].clone();
        last["record"] = json!("second");
        last[field] = invalid;
        body["items"].as_array_mut().unwrap().push(last);
        rejected_page(&changed(&body));
    }
}

#[test]
fn page_markers_distinguish_absence_end_and_continuation() {
    let mut body = sample(PAGE).0;
    body["items"] = json!([]);
    let reply = changed(&body);
    assert_eq!(
        reply.page(&mut ReadSet::new(SELECTED), None, &["cursor9"]),
        Some(Markers {
            next: None,
            after: "cursor9"
        })
    );
    let longest = "a".repeat(64);
    body["next"] = json!(longest);
    let next = changed(&body);
    assert_eq!(
        next.page(&mut ReadSet::new(SELECTED), Some("cursor9"), &["seen"]),
        Some(Markers {
            next: Some(&longest),
            after: "cursor9"
        })
    );
    for (field, invalid) in [
        ("next", json!("seen")),
        ("next", json!("a".repeat(65))),
        ("next", json!(0)),
        ("changesAfter", json!("new")),
        ("changesAfter", Value::Null),
    ] {
        let mut bad = sample(PAGE).0;
        bad[field] = invalid;
        rejected_page(&changed(&bad));
    }
    for field in ["next", "changesAfter", "items"] {
        let mut missing = sample(PAGE).0;
        missing.as_object_mut().unwrap().remove(field);
        rejected_page(&changed(&missing));
    }
}

#[test]
fn page_capacity_is_atomic_on_a_conflicting_final_record() {
    let mut body = sample(PAGE).0;
    let items = body["items"].as_array_mut().unwrap();
    let first = items[0].clone();
    for index in 1..PAGE_LIMIT {
        let mut item = first.clone();
        item["record"] = json!(format!("object-{index}"));
        items.push(item);
    }
    body["next"] = json!("continue");
    let full = changed(&body);
    let mut reads = ReadSet::new(SELECTED);
    assert!(full.page(&mut reads, None, &[]).is_some());
    assert_eq!(reads.known.len(), PAGE_LIMIT);
    let mut conflict = first;
    conflict["kind"] = json!("lot");
    body["items"][PAGE_LIMIT - 1] = conflict;
    rejected_page(&changed(&body));
    body["items"][PAGE_LIMIT - 1]["record"] = json!("other");
    body["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({"record":"more","kind":"object","revision":"r4","archived":false}));
    rejected_page(&changed(&body));
}

#[test]
fn preview_kind_survives_a_conflicting_page() {
    let preview = sample(RECORD);
    let mut body = sample(PAGE).0;
    body["items"][0]["kind"] = json!("lot");
    let wrong = changed(&body);
    let mut reads = ReadSet::new(SELECTED);
    assert!(preview.preview(&mut reads, TARGET, TAG));
    assert_eq!(wrong.page(&mut reads, None, &[]), None);
    assert!(matches!(
        reads.known.get(&RecordId(TARGET)),
        Some(super::Kind::Object)
    ));
    assert!(preview.preview(&mut reads, TARGET, TAG));
}
```
