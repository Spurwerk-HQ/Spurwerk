# Inventory refusal bodies in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the fixtures](comparison-setup.md#run) · [Schema checks](inventory-controls.md) · [Decoded challenges](inventory-replies.md)

## Scope

The nine tests below exercise all 16 [problem types](exchange.json)
against HTTP statuses 400 through 599. The caller selects the operation
from the request. Use `Head` for `uploadOffset`, `Append` for `uploadAppend`
and `Ordinary` for the other ten inventory operations. HEAD requires zero
bytes even for an error covered by the [default response](openapi.json).
For an append, 409 only permits `offset`. Elsewhere the shared problem
schema also allows `conflict` and `key-reuse` for 409. Require agreement
between the type, body status and actual HTTP status. A 412 can only
mean `stale` and a 416 can only mean `range`.

Check the one MiB bound before decoding. Read the three required scalar
fields once, reject repeated decoded names and count Unicode scalar
values in the title. Reuse the [envelope checks](../0.1.0-draft.2/wire-check/src/wire.rs)
for noncharacters and excess fields.

The fixture uses integer tokens for status. Report floating-point
representations as unsupported in this trial. A comparison after rounding
could accept a fraction near 401. This leaves the [exchange schema](exchange.json)
unchanged. For example, 401.0 still represents an integer under JSON Schema.
The separate [OAuth seconds rule](../0.1.0-draft.2/authorisation.md#seconds-in-json-replies)
does not govern inventory status codes.

Check [append progress](upload-progress.md), request correlation and retry decisions separately.
Passing the body check alone never authorises a retry or nonce update.
The reader builds no JSON tree. The decoder can still allocate temporary
space for escaped strings and number tokens before a visitor sees them.
An external reader must [bound each allocation](../0.1.0-draft.2/README.md)
first. General HTTP processing and external messages remain out of scope.

Checked on 23 December 2026 against [RFC 9110 §9.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.2),
[RFC 9457 §3.1.2](https://www.rfc-editor.org/rfc/rfc9457.html#section-3.1.2)
[OpenAPI 3.2.1 responses](https://spec.openapis.org/oas/v3.2.1.html#responses-object)
and [JSON Schema Validation 2020-12 §6.1.1](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.1.1).

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Body checks for synthetic inventory and file refusals.

use std::fmt::{self, Formatter};

use serde_core::de::{DeserializeSeed, Deserializer, Error, MapAccess, Visitor};

use crate::wire;

const BODY_LIMIT: usize = 1 << 20;
const MAX_TITLE: usize = 120;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Ordinary,
    Append,
    Head,
}

#[derive(Debug, Eq, PartialEq)]
enum Failure {
    Envelope,
    NumberFormat,
    Problem,
}

#[derive(Clone, Copy)]
struct Problem {
    operation: Operation,
    status: u16,
}

impl Problem {
    fn accepts(self, kind: &str) -> bool {
        let Some(suffix) = kind.strip_prefix("urn:spurwerk:depot:") else {
            return false;
        };
        match (self.status, suffix) {
            (409, "conflict" | "key-reuse") => self.operation != Operation::Append,
            (400, "invalid" | "digest")
            | (401, "authentication")
            | (403, "denied")
            | (404, "unavailable")
            | (409, "offset")
            | (410, "expired")
            | (412, "stale")
            | (413, "limit")
            | (415, "unsupported")
            | (416, "range")
            | (428, "precondition")
            | (429, "throttled")
            | (503, "busy") => true,
            _ => false,
        }
    }
}

fn check(operation: Operation, status: u16, bytes: &[u8]) -> Result<(), Failure> {
    if !(400..=599).contains(&status) {
        return Err(Failure::Problem);
    }
    if operation == Operation::Head {
        return if bytes.is_empty() {
            Ok(())
        } else {
            Err(Failure::Problem)
        };
    }
    if bytes.len() > BODY_LIMIT {
        return Err(Failure::Envelope);
    }
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    let result = decoder
        .deserialize_map(Problem { operation, status })
        .map_err(|_invalid_map| Failure::Envelope)?;
    decoder.end().map_err(|_trailing_data| Failure::Envelope)?;
    result
}

impl<'de> Visitor<'de> for Problem {
    type Value = Result<(), Failure>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("one inventory problem")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut kind = None;
        let mut title = None;
        let mut status = None;
        for _ in 0..3 {
            match map.next_key_seed(FieldName)? {
                Some(Field::Type) if kind.is_none() => {
                    kind = Some(map.next_value_seed(Text::Type(self))?);
                }
                Some(Field::Title) if title.is_none() => {
                    title = Some(map.next_value_seed(Text::Title)?);
                }
                Some(Field::Status) if status.is_none() => {
                    status = Some(map.next_value::<serde_json::Number>()?);
                }
                Some(_) => return Err(Error::custom("duplicate problem field")),
                None => return Ok(Err(Failure::Problem)),
            }
        }
        map.next_key_seed(wire::Excess)?;
        let Some(number) = status else {
            return Ok(Err(Failure::Problem));
        };
        if number.is_f64() {
            return Ok(Err(Failure::NumberFormat));
        }
        if kind == Some(true)
            && title == Some(true)
            && number.as_u64() == Some(u64::from(self.status))
        {
            Ok(Ok(()))
        } else {
            Ok(Err(Failure::Problem))
        }
    }
}

enum Field {
    Type,
    Title,
    Status,
}

struct FieldName;

impl<'de> DeserializeSeed<'de> for FieldName {
    type Value = Field;

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<Field, D::Error> {
        decoder.deserialize_identifier(self)
    }
}

impl Visitor<'_> for FieldName {
    type Value = Field;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a problem field name")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Field, E> {
        match name {
            "type" => Ok(Field::Type),
            "title" => Ok(Field::Title),
            "status" => Ok(Field::Status),
            _ => Err(E::custom("unknown problem field")),
        }
    }
}

enum Text {
    Type(Problem),
    Title,
}

impl<'de> DeserializeSeed<'de> for Text {
    type Value = bool;

    fn deserialize<D: Deserializer<'de>>(self, decoder: D) -> Result<bool, D::Error> {
        decoder.deserialize_str(self)
    }
}

impl Visitor<'_> for Text {
    type Value = bool;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a problem type or title")
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<bool, E> {
        wire::text(text)?;
        Ok(match self {
            Self::Type(problem) => problem.accepts(text),
            Self::Title => (1..=MAX_TITLE).contains(&text.chars().count()),
        })
    }
}

const AUTH: &str = r#"{"type":"urn:spurwerk:depot:authentication","status":401,"title":"Test"}"#;
const BUSY: &str = r#"{"type":"urn:spurwerk:depot:busy","status":503,"title":"Test"}"#;

#[test]
fn same_status_and_problem_required() {
    for (status, body) in [(401, AUTH), (503, BUSY)] {
        for actual in 400..=599 {
            assert_eq!(
                check(Operation::Ordinary, actual, body.as_bytes()).is_ok(),
                actual == status
            );
        }
        let number = status.to_string();
        for other in [401, 403, 503] {
            if status != other {
                let changed = body.replace(&number, &other.to_string());
                for actual in [status, other] {
                    assert!(check(Operation::Ordinary, actual, changed.as_bytes()).is_err());
                }
            }
        }
    }
}

#[test]
fn head_requires_zero_bytes() {
    for status in 400..=599 {
        assert_eq!(check(Operation::Head, status, b""), Ok(()));
        assert!(check(Operation::Ordinary, status, b"").is_err());
        for body in [" ", "null", AUTH, BUSY] {
            assert!(check(Operation::Head, status, body.as_bytes()).is_err());
        }
    }
    for status in [199, 204, 399, 600] {
        assert!(check(Operation::Head, status, b"").is_err());
    }
}

#[test]
fn titles_count_unicode_scalars() {
    for length in [0, 1, 120, 121] {
        let body = BUSY.replace("Test", &"\u{1f682}".repeat(length));
        assert_eq!(
            check(Operation::Ordinary, 503, body.as_bytes()).is_ok(),
            matches!(length, 1 | 120)
        );
    }
}

#[test]
fn exact_members_and_types_required() {
    for body in [
        AUTH.replace(r#""title":"Test""#, r#""detail":"Test""#),
        AUTH.replace(r#""Test""#, "true"),
        AUTH.replace("401", r#""401""#),
        AUTH.replace("authentication", "Authentication"),
        AUTH.replace('}', r#","detail":"Test"}"#),
        String::from("[]"),
    ] {
        assert!(check(Operation::Ordinary, 401, body.as_bytes()).is_err());
    }
}

#[test]
fn envelope_checked_before_acceptance() {
    for body in [
        AUTH.replace('{', r#"{"\u0073tatus":403,"#),
        AUTH.replace("Test", r"\ufdd0"),
        format!("{AUTH} {BUSY}"),
        format!("{AUTH}{}", " ".repeat(1 << 20)),
    ] {
        assert_eq!(
            check(Operation::Ordinary, 401, body.as_bytes()),
            Err(Failure::Envelope)
        );
    }
    let escaped = AUTH.replace("status", r"\u0073tatus");
    assert_eq!(check(Operation::Ordinary, 401, escaped.as_bytes()), Ok(()));
}

#[test]
fn never_decide_from_a_rounded_number() {
    for spelling in ["401.0", "4.01e2", "401.00000000000000001"] {
        let body = AUTH.replace("401", spelling);
        assert_eq!(
            check(Operation::Ordinary, 401, body.as_bytes()),
            Err(Failure::NumberFormat)
        );
    }
}

#[test]
fn default_problems_must_match_http_status() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../exchange.json")).expect("exchange schema");
    let alternatives = schema["$defs"]["problem"]["oneOf"]
        .as_array()
        .expect("problem cases");
    assert_eq!(alternatives.len(), 16);
    for case in alternatives {
        let properties = &case["properties"];
        let status = properties["status"]["const"].as_u64().expect("status");
        let kind = properties["type"]["const"].as_str().expect("problem type");
        let bytes = problem_bytes(kind, status);
        for actual in 400..=599 {
            let expected = u64::from(actual) == status;
            assert_eq!(
                check(Operation::Ordinary, actual, &bytes).is_ok(),
                expected,
                "{kind} at {actual}"
            );
            let append = actual != 409 || kind == "urn:spurwerk:depot:offset";
            assert_eq!(
                check(Operation::Append, actual, &bytes).is_ok(),
                expected && append,
                "append {kind} at {actual}"
            );
            if !expected {
                let changed = problem_bytes(kind, u64::from(actual));
                assert!(
                    check(Operation::Ordinary, actual, &changed).is_err(),
                    "wrong type {kind} for {actual}"
                );
            }
        }
    }
}

fn problem_bytes(kind: &str, status: u64) -> Vec<u8> {
    let body = serde_json::json!({"type":kind, "title":"Test", "status":status});
    serde_json::to_vec(&body).expect("problem bytes")
}

#[test]
fn rejects_duplicate_or_nested_fields_in_any_position() {
    for body in [
        r#"{"type":"a","\u0074ype":"b","status":401}"#,
        r#"{"title":"Test","title":"Test","status":401}"#,
        r#"{"status":401,"status":401,"title":"Test"}"#,
        r#"{"title":[],"status":401,"type":"urn:spurwerk:depot:authentication"}"#,
    ] {
        assert_eq!(
            check(Operation::Ordinary, 401, body.as_bytes()),
            Err(Failure::Envelope)
        );
    }
}

#[test]
fn permits_exactly_one_mebibyte_including_whitespace() {
    let mut body = AUTH.as_bytes().to_vec();
    body.resize(1 << 20, b' ');
    assert_eq!(check(Operation::Ordinary, 401, &body), Ok(()));
    body.push(b' ');
    assert_eq!(
        check(Operation::Ordinary, 401, &body),
        Err(Failure::Envelope)
    );
}

#[path = "progress.rs"]
mod progress;
```
