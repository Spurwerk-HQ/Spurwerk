# Mutation receipts in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the fixtures](comparison-setup.md#run) · [Receipt schema](exchange.json) · [Operation responses](openapi.json)

## Scope

Check the actual bytes of a successful create, edit, stock change or
outcome lookup before [reviewing access to each record](../0.1.0-draft.2/checks.md#receipt-target-comparison).
The [request reader](write-receipts.md) derives the expected fields
from the selected inventory and a checked write. Keep it in the same
pairing. The caller selects the response route and passes the single
parsed ETag value. The body cannot select its own operation,
inventory, restore generation or route.

Require HTTP 201 only for a direct creation. An outcome lookup on the
same creation requires 200. Compare the quoted revision exactly. A new
record gets its ID from Depot. Existing records keep their original ID.
Only splitting a lot returns a second distinct ID in `created`.

The [shared reader](receipt-fields.md) accepts either field set in any order.
A match consumes the name after JSON unescaping. Reject a missing, repeated or
extra name at either level. Limit the whole input to one MiB and check
[token lengths](receipt-fields.md#token-limits-before-decoding) before
decoding. The visitor never builds a JSON tree.

After the complete message matches, [check read access](write-receipts.md#record-access)
to each affected record. A successful review does not settle a queue entry.
Verify the pairing, request lifetime, field grants and response headers separately. A quoted revision identifies the returned
record version. It cannot prove freshness on its own. Only fixed synthetic
examples are in scope. No file, network or interactive message reader is
provided.

Checked [RFC 9110 §8.8.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.8.3.2)
and [RFC 7493 §2.3](https://www.rfc-editor.org/rfc/rfc7493.html#section-2.3)
on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match a synthetic receipt and check current read access to every target.

use super::super::RecordId;
use super::super::identifier::valid_id;
use super::super::receipt_fields::{self, Context, Rule, Text, exact};
use super::{Grant, Kind, Pending, Route, Target};

impl Pending<'_> {
    /// Requires a complete matching response and current access to every returned record.
    #[must_use]
    pub(in super::super) fn review(
        self,
        mut access: impl FnMut(Context<'_>, Kind, RecordId<'_>) -> Grant,
        route: Route,
        status: u16,
        tag: &str,
        body: &[u8],
    ) -> bool {
        let expected = match (route, self.target) {
            (Route::Direct, Target::New) => 201,
            (Route::Direct, Target::Existing(_) | Target::Split(_)) | (Route::Outcome, _) => 200,
        };
        let Some(revision) = tag
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
        else {
            return false;
        };
        if status != expected || !valid_id(revision) {
            return false;
        }
        let mut assigned = None;
        if !self.matches_body(revision, body, &mut assigned) {
            return false;
        }
        let mut permits = |id| access(self.context, self.kind, RecordId(id)) == Grant::Both;
        match self.target {
            Target::New => assigned.as_deref().is_some_and(permits),
            Target::Existing(id) => permits(id),
            Target::Split(id) => assigned
                .as_deref()
                .is_some_and(|new| id != new && permits(id) && permits(new)),
        }
    }

    #[must_use]
    fn matches_body(self, revision: &str, body: &[u8], assigned: &mut Option<String>) -> bool {
        let kind = match self.kind {
            Kind::Article => "article",
            Kind::Object => "object",
            Kind::Lot => "lot",
            Kind::Definition | Kind::Location => return false,
        };
        let context = ("context", Rule::Context(self.context));
        let operation = ("operation", exact(self.operation));
        let kind = ("kind", exact(kind));
        let revision = ("revision", exact(revision));
        let assigned_id = Rule::Text(Text::Assigned(assigned));
        let (record, created) = match self.target {
            Target::New => (assigned_id, None),
            Target::Existing(id) => (exact(id), None),
            Target::Split(id) if self.kind == Kind::Lot => (exact(id), Some(assigned_id)),
            Target::Split(_) => return false,
        };
        let record = ("record", record);
        match created {
            Some(rule) => receipt_fields::matches(
                body,
                [
                    context,
                    operation,
                    kind,
                    revision,
                    record,
                    ("created", rule),
                ],
            ),
            None => receipt_fields::matches(body, [context, operation, kind, revision, record]),
        }
    }
}

const EDIT: &str = include_str!("../../examples/receipt.json");
const TAG: &str = r#""r3""#;
const PENDING: Pending<'static> = Pending {
    context: Context {
        instance: "test-site",
        inventory: "sample-ho",
        generation: "g1",
    },
    operation: "op17",
    kind: Kind::Object,
    target: Target::Existing("vehicle-17"),
};

#[test]
fn the_selected_change_and_generation_must_match() {
    for route in [Route::Direct, Route::Outcome] {
        assert!(PENDING.review(|_, _, _| Grant::Both, route, 200, TAG, EDIT.as_bytes()));
        for value in [
            "test-site",
            "sample-ho",
            "g1",
            "op17",
            "object",
            "vehicle-17",
            "r3",
        ] {
            let other = EDIT.replace(value, &value.to_ascii_uppercase());
            assert!(
                !PENDING.review(|_, _, _| Grant::Both, route, 200, TAG, other.as_bytes()),
                "{value}"
            );
        }
        let old = EDIT.replace("draft.3", "draft.2");
        assert!(!PENDING.review(|_, _, _| Grant::Both, route, 200, TAG, old.as_bytes()));
        assert!(!PENDING.review(|_, _, _| Grant::Both, route, 201, TAG, EDIT.as_bytes()));
    }
}

#[test]
fn only_the_exact_strong_revision_is_accepted() {
    for tag in [
        "",
        "*",
        "r3",
        "\"R3\"",
        "W/\"r3\"",
        "\"r3\", \"r3\"",
        "\"r3\"\n",
    ] {
        assert!(!PENDING.review(
            |_, _, _| Grant::Both,
            Route::Direct,
            200,
            tag,
            EDIT.as_bytes()
        ));
    }
    for revision in ["", "a.b", "r3\n", &"x".repeat(65)] {
        let tag = format!("\"{revision}\"");
        let body = EDIT.replace(TAG, &serde_json::to_string(revision).unwrap());
        assert!(!PENDING.review(
            |_, _, _| Grant::Both,
            Route::Outcome,
            200,
            &tag,
            body.as_bytes()
        ));
    }
}

#[test]
fn only_creation_accepts_a_server_assigned_primary_id() {
    let creation = Pending {
        target: Target::New,
        ..PENDING
    };
    for (route, status, wrong) in [(Route::Direct, 201, 200), (Route::Outcome, 200, 201)] {
        for id in ["_", &"Z9-_".repeat(16)] {
            let body = EDIT.replace("vehicle-17", id);
            assert!(creation.review(|_, _, _| Grant::Both, route, status, TAG, body.as_bytes()));
            assert!(!creation.review(|_, _, _| Grant::Both, route, wrong, TAG, body.as_bytes()));
            assert!(!PENDING.review(|_, _, _| Grant::Both, route, status, TAG, body.as_bytes()));
        }
        for id in ["", "x/y", "x ", &"A".repeat(65)] {
            let body = EDIT.replace("vehicle-17", id);
            assert!(!creation.review(|_, _, _| Grant::Both, route, status, TAG, body.as_bytes()));
        }
    }
}

#[test]
fn only_a_split_has_a_second_distinct_lot() {
    let split = Pending {
        kind: Kind::Lot,
        target: Target::Split("lot-1"),
        ..PENDING
    };
    let single = Pending {
        target: Target::Existing("lot-1"),
        ..split
    };
    let mut body: serde_json::Value = serde_json::from_str(EDIT).unwrap();
    let invalid = Pending {
        target: Target::Split("vehicle-17"),
        ..PENDING
    };
    body["created"] = "vehicle-18".into();
    assert!(!invalid.review(
        |_, _, _| Grant::Both,
        Route::Direct,
        200,
        TAG,
        &serde_json::to_vec(&body).unwrap()
    ));
    body.as_object_mut().unwrap().remove("created");
    body["kind"] = "lot".into();
    body["record"] = "lot-1".into();
    let bytes = serde_json::to_vec(&body).unwrap();
    assert!(single.review(|_, _, _| Grant::Both, Route::Direct, 200, TAG, &bytes));
    assert!(!split.review(|_, _, _| Grant::Both, Route::Direct, 200, TAG, &bytes));
    for (id, valid) in [("lot-2", true), ("lot-1", false), ("", false), ("?", false)] {
        body["created"] = id.into();
        let bytes = serde_json::to_vec(&body).unwrap();
        for route in [Route::Direct, Route::Outcome] {
            assert_eq!(
                split.review(|_, _, _| Grant::Both, route, 200, TAG, &bytes),
                valid
            );
            assert!(!single.review(|_, _, _| Grant::Both, route, 200, TAG, &bytes));
        }
    }
}

fn reject(body: &serde_json::Value) {
    assert!(!PENDING.review(
        |_, _, _| Grant::Both,
        Route::Direct,
        200,
        TAG,
        &serde_json::to_vec(body).unwrap()
    ));
}

#[test]
fn both_objects_are_closed_and_require_every_field() {
    let mut body: serde_json::Value = serde_json::from_str(EDIT).unwrap();
    for path in ["/context", ""] {
        let names: Vec<_> = body
            .pointer(path)
            .unwrap()
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        for name in names {
            let removed = body
                .pointer_mut(path)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(&name)
                .unwrap();
            reject(&body);
            body.pointer_mut(path).unwrap()[&name] = serde_json::Value::Null;
            reject(&body);
            body.pointer_mut(path).unwrap()[&name] = removed;
        }
    }
    for (key, extra) in [
        ("operation", r#""\u006fperation":"op17""#),
        ("instance", r#""\u0069nstance":"test-site""#),
        ("kind", r#""created":null"#),
        ("generation", r#""foreign":true"#),
    ] {
        let name = format!("\"{key}\":");
        let changed = EDIT.replace(&name, &format!("{extra},{name}"));
        assert_ne!(changed, EDIT);
        assert!(!PENDING.review(
            |_, _, _| Grant::Both,
            Route::Direct,
            200,
            TAG,
            changed.as_bytes()
        ));
    }
}

#[test]
fn escaped_names_can_only_satisfy_one_field() {
    let escaped = EDIT
        .replace("operation", r"\u006fperation")
        .replace("inventory", r"\u0069nventory");
    assert!(PENDING.review(
        |_, _, _| Grant::Both,
        Route::Direct,
        200,
        TAG,
        escaped.as_bytes()
    ));
    for (old, duplicate) in [
        (r#""kind": "object""#, r#""operation": "op17""#),
        (r#""generation": "g1""#, r#""inventory": "sample-ho""#),
    ] {
        let repeated = escaped.replace(old, duplicate);
        assert_ne!(repeated, escaped);
        assert!(!PENDING.review(
            |_, _, _| Grant::Both,
            Route::Outcome,
            200,
            TAG,
            repeated.as_bytes()
        ));
    }
}

#[test]
fn the_limit_applies_to_the_entire_message() {
    let escaped = EDIT.replace("op17", r"\u006fp17");
    let mut body = escaped.into_bytes();
    body.resize(1 << 20, b' ');
    assert!(PENDING.review(|_, _, _| Grant::Both, Route::Outcome, 200, TAG, &body));
    body.push(b' ');
    assert!(!PENDING.review(|_, _, _| Grant::Both, Route::Outcome, 200, TAG, &body));
    for suffix in ["{}", "false", "x"] {
        let body = format!("{EDIT}{suffix}");
        assert!(!PENDING.review(
            |_, _, _| Grant::Both,
            Route::Direct,
            200,
            TAG,
            body.as_bytes()
        ));
    }
}
```
