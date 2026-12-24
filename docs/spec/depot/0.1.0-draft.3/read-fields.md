# Projected inventory fields

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Read envelopes](raw-reads.md) · [Run the checks](comparison-setup.md#run)

## Validation order

Validate the [view](exchange.json) in a single preview and on every item
in a page before reserving any record ID. Require at least one member
in a supplied group. Reject unknown names even if the value is null.
Restrict placements and definition metadata by kind before interpreting
a clear. Keep an empty placement list distinct from a missing projection.

First check the shapes below, including each cost, extension, placement
and [vehicle measurement](read-clearance.md). Only after the entire
response passes, apply the [decoded value checks](../0.1.0-draft.2/wire-check/tests/record_values/review.rs).
They assume well-formed money and list entries. The fixed fixtures support
EUR, CHF, JPY and KWD and use the fan and inscription definitions.
A response cannot supply its own trusted definitions or currency rules.

Check the [technical count spelling](README.md#equipment-counts) before
accepting any of the three counts. The pinned JSON reader preserves the
distinction between unsigned integer tokens and negative zero, fractions
or exponents. The [byte cases](read-cases.md) exercise this behaviour
without first converting the test tokens to numbers. Recheck on each
reader update. Authorisation, dispatch and recovery checks remain separate.

## Fields

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Validate inventory field shapes before applying the decoded value rules.

use serde_json::Value;

use super::super::Kind;
use super::clearance;
use super::scalar;

const LIST: usize = 32;
const MAX_PLACEMENTS: usize = 100;
const LONG_TEXT: usize = 2048;

fn object(value: &Value, required: &[&str], field: impl Fn(&str, &Value) -> bool) -> bool {
    value.as_object().is_some_and(|map| {
        !map.is_empty()
            && required.iter().all(|key| map.contains_key(*key))
            && map.iter().all(|(key, value)| field(key, value))
    })
}

fn identifier(value: &Value) -> bool {
    super::id(value).is_some()
}

fn quantity(value: &Value) -> bool {
    let amount = &value["amount"];
    super::closed(value, ["amount", "unit"])
        && scalar::decimal(amount)
        && match value["unit"].as_str() {
            Some("piece") => amount.as_str().is_some_and(|s| !s.contains('.')),
            Some("mm" | "m") => true,
            _ => false,
        }
}

pub(super) fn positive_quantity(value: &Value) -> bool {
    quantity(value) && scalar::positive(&value["amount"])
}

fn placement(value: &Value) -> bool {
    super::closed(value, ["locationId", "quantity"])
        && identifier(&value["locationId"])
        && positive_quantity(&value["quantity"])
}

fn movement(value: &Value) -> bool {
    object(value, &["from", "to", "quantity"], |key, entry| match key {
        "from" | "to" | "operation" => identifier(entry),
        "quantity" => positive_quantity(entry),
        _ => false,
    })
}

fn money(value: &Value) -> bool {
    super::closed(value, ["currency", "amount"])
        && scalar::decimal(&value["amount"])
        && value["currency"]
            .as_str()
            .is_some_and(|code| code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase()))
}

fn purchase(value: &Value) -> bool {
    object(value, &[], |key, entry| match key {
        "price" | "discount" | "shipping" => money(entry),
        "dealer" | "reference" => scalar::name(entry),
        "purchased" => entry.is_string(),
        "quantity" => quantity(entry),
        "serviceCosts" => scalar::list(entry, 1, LIST, |cost| {
            super::closed(cost, ["entryId", "cost"])
                && identifier(&cost["entryId"])
                && money(&cost["cost"])
        }),
        _ => false,
    })
}

fn warranty(value: &Value) -> bool {
    object(value, &["provider"], |key, entry| match key {
        "provider" => scalar::name(entry),
        "start" | "end" => entry.is_string(),
        "terms" => scalar::text(entry, LONG_TEXT),
        "extensions" => scalar::list(entry, 1, LIST, |extension| {
            super::closed(extension, ["until", "terms"])
                && extension["until"].is_string()
                && scalar::text(&extension["terms"], LONG_TEXT)
        }),
        _ => false,
    })
}

fn service(value: &Value) -> bool {
    object(value, &["entryId", "day", "work"], |key, entry| match key {
        "entryId" => identifier(entry),
        "day" | "due" => entry.is_string(),
        "work" => scalar::text(entry, 1024),
        _ => false,
    })
}

fn technical(value: &Value) -> bool {
    object(value, &[], |key, entry| match key {
        "scale" | "system" | "decoder" | "prototype" | "railway" | "era" | "class"
        | "runningNumber" | "nominalSize" | "traction" => scalar::name(entry),
        "gaugeMm" | "minimumRadiusMm" | "massG" | "currentMa" => scalar::decimal(entry),
        "wheelsets" | "standards" | "protocols" => scalar::list(entry, 1, LIST, scalar::name),
        "functions" => scalar::list(entry, 1, 128, scalar::name),
        "drive" => matches!(
            entry.as_str(),
            Some("fitted" | "prepared" | "absent" | "unknown")
        ),
        "axles" | "bogies" | "tractionTyres" => entry
            .as_u64()
            .is_some_and(|n| u8::try_from(n).is_ok() && (key != "axles" || n > 0)),
        _ => false,
    })
}

fn media(value: &Value) -> bool {
    super::closed(value, ["fileId", "caption"])
        && identifier(&value["fileId"])
        && scalar::name(&value["caption"])
}

fn custom(value: &Value) -> bool {
    super::closed(value, ["definition", "version", "value"])
        && identifier(&value["definition"])
        && identifier(&value["version"])
        && scalar::text(&value["value"], 512)
}

fn optional(key: &str, value: &Value) -> bool {
    let present = match key {
        "manufacturer" | "number" | "variant" | "source" => scalar::name(value),
        "category" => matches!(
            value.as_str(),
            Some(
                "locomotive"
                    | "coach"
                    | "wagon"
                    | "track"
                    | "turnout"
                    | "signal"
                    | "scenery"
                    | "other"
            )
        ),
        "articleId" | "locationId" | "parentId" | "definitionVersion" => identifier(value),
        "notes" => scalar::text(value, LONG_TEXT),
        "valueType" => matches!(value.as_str(), Some("text" | "decimal" | "date")),
        "dimensions" => clearance::dimensions(value),
        "technical" => technical(value),
        "maintenance" => scalar::list(value, 1, LIST, service),
        "custom" => scalar::list(value, 1, LIST, custom),
        "photos" | "documents" => scalar::list(value, 1, LIST, media),
        "available" | "balance" => quantity(value),
        "movements" => scalar::list(value, 1, LIST, movement),
        "placements" => scalar::list(value, 0, MAX_PLACEMENTS, placement),
        "purchase" => purchase(value),
        "warranty" => warranty(value),
        "receipts" | "warrantyFiles" => scalar::list(value, 1, LIST, identifier),
        _ => return false,
    };
    present || value.is_null()
}

pub(super) fn valid(item: &Value, fields: &Value) -> bool {
    let Some(kind) = Kind::of(item) else {
        return false;
    };
    object(fields, &[], |key, entry| match key {
        "name" => scalar::name(entry),
        "placements" if kind != Kind::Lot => false,
        "definitionVersion" | "valueType" if kind != Kind::Definition => false,
        _ => optional(key, entry),
    })
}
```

## Shared limits

Count decoded Unicode scalar values for text. The bounded syntax pass
runs first. Use the existing exact thousandths conversion for quantities
and measurements. See [string lengths](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.3.1)
and the [field matrix](../0.1.0-draft.2/fields.md#presence-and-units),
checked on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check bounded arrays, names and decimal strings shared across projections.

use serde_json::Value;

use crate::exact;

const MAX_NAME: usize = 120;

pub(super) fn list(value: &Value, min: usize, max: usize, item: impl Fn(&Value) -> bool) -> bool {
    value
        .as_array()
        .is_some_and(|items| (min..=max).contains(&items.len()) && items.iter().all(item))
}

pub(super) fn text(value: &Value, limit: usize) -> bool {
    value
        .as_str()
        .is_some_and(|s| !s.is_empty() && s.chars().count() <= limit)
}

pub(super) fn name(value: &Value) -> bool {
    text(value, MAX_NAME)
}

pub(super) fn decimal(value: &Value) -> bool {
    value.as_str().and_then(exact::thousandths).is_some()
}

pub(super) fn positive(value: &Value) -> bool {
    value
        .as_str()
        .and_then(exact::thousandths)
        .is_some_and(|n| n > 0)
}
```
