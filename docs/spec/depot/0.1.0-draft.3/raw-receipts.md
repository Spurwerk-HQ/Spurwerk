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
The caller supplies the approved request in the same pairing, an authorised
kind and valid identifiers. It selects the route from the request and passes
the single parsed ETag value. The body cannot select its own operation,
inventory, restore generation or route.

Require HTTP 201 only for a direct creation. An outcome lookup on the
same creation requires 200. Compare the quoted revision exactly. A new
record gets its ID from Depot. Existing records keep their original ID.
Only splitting a lot returns a second distinct ID in `created`.

The two fixed sets of required fields accept arbitrary order. A match
consumes the name after JSON unescaping. Reject a missing, repeated or
extra name at either level. Limit the whole input to one MiB before
decoding. The visitor never builds a JSON tree. Serde can allocate
temporary storage for escaped text within that limit.

A matching receipt is eligible for further review. It does not settle a
queue entry. Verify the pairing, current permissions, request lifetime and
response headers separately. A quoted revision identifies the returned
record version. It cannot prove freshness on its own. Only fixed synthetic
examples are in scope. No file, network or interactive message reader is
provided.

Checked [RFC 9110 §8.8.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.8.3.2)
and [RFC 7493 §2.3](https://www.rfc-editor.org/rfc/rfc7493.html#section-2.3)
on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match a synthetic mutation receipt to the pending request before access review.

use std::fmt::{self, Formatter};

use serde_core::de::{DeserializeSeed, Deserializer, Error, MapAccess, Visitor};

use crate::wire;

const BODY_LIMIT: usize = 1 << 20;
const MAX_ID_BYTES: usize = 64;

#[derive(Clone, Copy)]
enum Target<'a> {
    New,
    Existing(&'a str),
    Split(&'a str),
}

#[derive(Clone, Copy)]
enum Route {
    Direct,
    Outcome,
}

#[derive(Clone, Copy)]
struct Pending<'a> {
    instance: &'a str,
    inventory: &'a str,
    generation: &'a str,
    operation: &'a str,
    kind: &'a str,
    target: Target<'a>,
}

fn valid_id(id: &str) -> bool {
    (1..=MAX_ID_BYTES).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

impl Pending<'_> {
    fn matches(self, route: Route, status: u16, tag: &str, body: &[u8]) -> bool {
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
        if body.len() > BODY_LIMIT || status != expected || !valid_id(revision) {
            return false;
        }
        let record = match self.target {
            Target::New => Rule::Text(Text::Assigned(None)),
            Target::Existing(id) | Target::Split(id) => exact(id),
        };
        let fields = [
            ("context", Rule::Context(self)),
            ("operation", exact(self.operation)),
            ("kind", exact(self.kind)),
            ("record", record),
            ("revision", exact(revision)),
        ];
        let mut decoder = serde_json::Deserializer::from_slice(body);
        let result = match self.target {
            Target::Split(id) if self.kind == "lot" => {
                let [context, operation, kind, record, revision] = fields;
                decoder.deserialize_map(Fields([
                    context,
                    operation,
                    kind,
                    record,
                    revision,
                    ("created", Rule::Text(Text::Assigned(Some(id)))),
                ]))
            }
            Target::Split(_) => return false,
            Target::New | Target::Existing(_) => decoder.deserialize_map(Fields(fields)),
        };
        result.is_ok() && decoder.end().is_ok()
    }
}

enum Rule<'a> {
    Text(Text<'a>),
    Context(Pending<'a>),
}

fn exact(value: &str) -> Rule<'_> {
    Rule::Text(Text::Exact(value))
}

struct Fields<'a, const N: usize>([(&'static str, Rule<'a>); N]);

impl<'de, const N: usize> Visitor<'de> for Fields<'_, N> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("one complete receipt or context")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<(), M::Error> {
        let mut missing = self.0.map(Some);
        for _ in 0..N {
            let Some(rule) = map.next_key_seed(Member(&mut missing))? else {
                return Err(Error::custom("incomplete receipt"));
            };
            map.next_value_seed(rule)?;
        }
        map.next_key_seed(wire::Excess)?;
        Ok(())
    }
}

struct Member<'a, 'b>(&'a mut [Option<(&'static str, Rule<'b>)>]);

impl<'de, 'b> DeserializeSeed<'de> for Member<'_, 'b> {
    type Value = Rule<'b>;

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<Self::Value, D::Error> {
        decoder.deserialize_str(self)
    }
}

impl<'b> Visitor<'_> for Member<'_, 'b> {
    type Value = Rule<'b>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("one outstanding field name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Self::Value, E> {
        self.0
            .iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|(key, _)| *key == name))
            .and_then(Option::take)
            .map(|(_, rule)| rule)
            .ok_or_else(|| E::custom("unknown or repeated receipt field"))
    }
}

impl<'de> DeserializeSeed<'de> for Rule<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<(), D::Error> {
        match self {
            Rule::Context(pending) => decoder.deserialize_map(Fields([
                ("version", exact("0.1.0-draft.3")),
                ("instance", exact(pending.instance)),
                ("inventory", exact(pending.inventory)),
                ("generation", exact(pending.generation)),
            ])),
            Rule::Text(rule) => decoder.deserialize_str(rule),
        }
    }
}

enum Text<'a> {
    Exact(&'a str),
    Assigned(Option<&'a str>),
}

impl Visitor<'_> for Text<'_> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("the expected text or an assigned identifier")
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<(), E> {
        let matches = match self {
            Text::Exact(expected) => expected == value,
            Text::Assigned(previous) => previous != Some(value) && valid_id(value),
        };
        if matches {
            Ok(())
        } else {
            Err(Error::custom("receipt mismatch"))
        }
    }
}

const EDIT: &str = include_str!("../../examples/receipt.json");
const TAG: &str = r#""r3""#;
const PENDING: Pending<'static> = Pending {
    instance: "test-site",
    inventory: "sample-ho",
    generation: "g1",
    operation: "op17",
    kind: "object",
    target: Target::Existing("vehicle-17"),
};

#[test]
fn the_selected_change_and_generation_must_match() {
    for route in [Route::Direct, Route::Outcome] {
        assert!(PENDING.matches(route, 200, TAG, EDIT.as_bytes()));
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
                !PENDING.matches(route, 200, TAG, other.as_bytes()),
                "{value}"
            );
        }
        let old = EDIT.replace("draft.3", "draft.2");
        assert!(!PENDING.matches(route, 200, TAG, old.as_bytes()));
        assert!(!PENDING.matches(route, 201, TAG, EDIT.as_bytes()));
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
        assert!(!PENDING.matches(Route::Direct, 200, tag, EDIT.as_bytes()));
    }
    for revision in ["", "a.b", "r3\n", &"x".repeat(65)] {
        let tag = format!("\"{revision}\"");
        let body = EDIT.replace(TAG, &serde_json::to_string(revision).unwrap());
        assert!(!PENDING.matches(Route::Outcome, 200, &tag, body.as_bytes()));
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
            assert!(creation.matches(route, status, TAG, body.as_bytes()));
            assert!(!creation.matches(route, wrong, TAG, body.as_bytes()));
            assert!(!PENDING.matches(route, status, TAG, body.as_bytes()));
        }
        for id in ["", "x/y", "x ", &"A".repeat(65)] {
            let body = EDIT.replace("vehicle-17", id);
            assert!(!creation.matches(route, status, TAG, body.as_bytes()));
        }
    }
}

#[test]
fn only_a_split_has_a_second_distinct_lot() {
    let split = Pending {
        kind: "lot",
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
    assert!(!invalid.matches(Route::Direct, 200, TAG, &serde_json::to_vec(&body).unwrap()));
    body.as_object_mut().unwrap().remove("created");
    body["kind"] = "lot".into();
    body["record"] = "lot-1".into();
    let bytes = serde_json::to_vec(&body).unwrap();
    assert!(single.matches(Route::Direct, 200, TAG, &bytes));
    assert!(!split.matches(Route::Direct, 200, TAG, &bytes));
    for (id, valid) in [("lot-2", true), ("lot-1", false), ("", false), ("?", false)] {
        body["created"] = id.into();
        let bytes = serde_json::to_vec(&body).unwrap();
        for route in [Route::Direct, Route::Outcome] {
            assert_eq!(split.matches(route, 200, TAG, &bytes), valid);
            assert!(!single.matches(route, 200, TAG, &bytes));
        }
    }
}

fn reject(body: &serde_json::Value) {
    assert!(!PENDING.matches(Route::Direct, 200, TAG, &serde_json::to_vec(body).unwrap()));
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
        assert!(!PENDING.matches(Route::Direct, 200, TAG, changed.as_bytes()));
    }
}

#[test]
fn escaped_names_can_only_satisfy_one_field() {
    let escaped = EDIT
        .replace("operation", r"\u006fperation")
        .replace("inventory", r"\u0069nventory");
    assert!(PENDING.matches(Route::Direct, 200, TAG, escaped.as_bytes()));
    for (old, duplicate) in [
        (r#""kind": "object""#, r#""operation": "op17""#),
        (r#""generation": "g1""#, r#""inventory": "sample-ho""#),
    ] {
        let repeated = escaped.replace(old, duplicate);
        assert_ne!(repeated, escaped);
        assert!(!PENDING.matches(Route::Outcome, 200, TAG, repeated.as_bytes()));
    }
}

#[test]
fn the_limit_applies_to_the_entire_message() {
    let escaped = EDIT.replace("op17", r"\u006fp17");
    let mut body = escaped.into_bytes();
    body.resize(1 << 20, b' ');
    assert!(PENDING.matches(Route::Outcome, 200, TAG, &body));
    body.push(b' ');
    assert!(!PENDING.matches(Route::Outcome, 200, TAG, &body));
    for suffix in ["{}", "false", "x"] {
        let body = format!("{EDIT}{suffix}");
        assert!(!PENDING.matches(Route::Direct, 200, TAG, body.as_bytes()));
    }
}
```
