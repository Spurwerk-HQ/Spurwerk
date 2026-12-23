# Inventory refusal bodies in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the fixtures](comparison-setup.md#run) · [Schema checks](inventory-controls.md) · [Decoded challenges](inventory-replies.md)

## Scope

The six tests below check original synthetic bytes for the 401 and 503
inventory refusals. Require exactly zero bytes
on HEAD. For the other eleven operations, match the HTTP status with
both the problem type and its status. Check the title in Unicode scalar
values after decoding. Run the [bounded reader](../0.1.0-draft.2/wire-check/src/wire.rs)
before selecting fields so duplicate names cannot disappear.

The fixture uses integer tokens for status. Report floating-point
representations as unsupported in this trial. A comparison after rounding
could accept a fraction near 401. This leaves the [exchange schema](exchange.json)
unchanged. For example, 401.0 still represents an integer under JSON Schema.
The separate [OAuth seconds rule](../0.1.0-draft.2/authorisation.md#seconds-in-json-replies)
does not govern inventory status codes.

Check headers, request correlation and retry decisions separately.
Passing the body check alone never authorises a retry or nonce update.
Within the envelope limits, this synthetic test builds the full JSON
value before checking the three fields and title length. An external
reader must [bound each allocation](../0.1.0-draft.2/README.md) first.
The test accepts no external messages. It covers neither other problem
types nor general HTTP processing.

Checked on 23 December 2026 against [RFC 9110 §9.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.2),
[RFC 9457 §3.1.2](https://www.rfc-editor.org/rfc/rfc9457.html#section-3.1.2)
and [JSON Schema Validation 2020-12 §6.1.1](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.1.1).

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Body checks for synthetic inventory authentication and capacity refusals.

use serde_json::Value;

use crate::wire;

#[derive(Clone, Copy)]
enum Operation {
    Ordinary,
    Head,
}

#[derive(Debug, Eq, PartialEq)]
enum Failure {
    Envelope,
    NumberFormat,
    Problem,
}

fn check(operation: Operation, status: u16, bytes: &[u8]) -> Result<(), Failure> {
    let kind = match status {
        401 => "urn:spurwerk:depot:authentication",
        503 => "urn:spurwerk:depot:busy",
        _ => return Err(Failure::Problem),
    };
    if let Operation::Head = operation {
        return if bytes.is_empty() {
            Ok(())
        } else {
            Err(Failure::Problem)
        };
    }
    wire::check(bytes).map_err(|_invalid_json| Failure::Envelope)?;
    let value: Value = serde_json::from_slice(bytes).map_err(|_invalid_json| Failure::Envelope)?;
    let fields = value.as_object().ok_or(Failure::Problem)?;
    let title = fields
        .get("title")
        .and_then(Value::as_str)
        .ok_or(Failure::Problem)?;
    if fields.len() != 3
        || !(1..=120).contains(&title.chars().count())
        || fields.get("type").and_then(Value::as_str) != Some(kind)
    {
        return Err(Failure::Problem);
    }
    let number = fields
        .get("status")
        .and_then(Value::as_number)
        .ok_or(Failure::Problem)?;
    if number.is_f64() {
        return Err(Failure::NumberFormat);
    }
    if number.as_u64() != Some(u64::from(status)) {
        return Err(Failure::Problem);
    }
    Ok(())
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
    for status in [401, 503] {
        assert_eq!(check(Operation::Head, status, b""), Ok(()));
        assert!(check(Operation::Ordinary, status, b"").is_err());
        for body in [" ", "null", AUTH, BUSY] {
            assert!(check(Operation::Head, status, body.as_bytes()).is_err());
        }
    }
    assert!(check(Operation::Head, 403, b"").is_err());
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
fn envelope_checked_before_selecting_fields() {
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
```
