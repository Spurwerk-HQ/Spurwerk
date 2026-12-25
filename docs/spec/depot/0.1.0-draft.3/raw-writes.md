# Record write requests in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Read envelopes](raw-reads.md) · [Run the checks](comparison-setup.md#run)

## Check one change

Use the original bytes with the intended kind, route and request metadata
selected independently of the body. Apply the same [bounded reader and
context check](raw-reads.md) as for previews. Match the inventory, operation,
record and strong revision condition using the [request check](../0.1.0-draft.2/wire-check/tests/record_retry.rs).
A matching header cannot make an invalid identifier valid.

Restrict changes to the writable [field set](exchange.json) before checking
[values](read-fields.md). Reject attempts to set or clear financial data,
warranties, associated evidence, balances and other projected fields.
Apply the [equipment count rule](README.md#equipment-counts) to both
creation and editing. Require a name on creation. A lot needs a positive
initial quantity and cannot carry dimensions or technical data. An edit
requires at least one field. Only edits can clear optional groups.

For stock requests check one action and its exact keys. A split needs
a lot. Validate positive quantities and whole pieces wherever a quantity
is required. The [eight cases](write-cases.md) exercise message validation
in isolation. The [paired cases](write-receipts.md) use the resulting
expectation to check a response on either route. A successful result
grants no rights. Separately check the
current record kind, grant, source and destination, available stock,
revision and retry state before applying a change.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Validate synthetic record changes against the intended route and kind.

#[path = "receipt.rs"]
mod receipt;

use serde_json::Value;

use super::super::Kind;
use super::read_fields::positive_quantity;
use super::receipt_fields::Context;
use super::{closed, closed_context, decode, id, read_fields};
use crate::{Method, Request, agrees, custom_grants, review};

/// Current record access under the selected member and installation.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Grant {
    Both,
    MemberDenied,
    InstallationDenied,
    BothDenied,
}

#[derive(Clone, Copy)]
enum Target<'a> {
    New,
    Existing(&'a str),
    Split(&'a str),
}

#[derive(Clone, Copy)]
/// The response path chosen by the caller before receiving a reply.
pub(super) enum Route {
    Direct,
    Outcome,
}

#[derive(Clone, Copy)]
/// The receipt fields fixed by a validated write in one selection.
pub(super) struct Pending<'a> {
    context: Context<'a>,
    operation: &'a str,
    kind: Kind,
    target: Target<'a>,
}

fn writable(kind: Kind, key: &str) -> bool {
    match key {
        "dimensions" | "technical" => matches!(kind, Kind::Article | Kind::Object),
        "name" | "manufacturer" | "number" | "variant" | "source" | "category" | "articleId"
        | "notes" | "maintenance" | "custom" | "photos" | "documents" => true,
        _ => false,
    }
}

fn changes(body: &Value, kind: Kind, fields: &Value) -> bool {
    Kind::of(body) == Some(kind)
        && fields
            .as_object()
            .is_some_and(|map| map.keys().all(|key| writable(kind, key)))
        && read_fields::valid(body, fields)
        && review::accepts(body, custom_grants::SELECTED)
}

fn create(body: &Value, kind: Kind) -> bool {
    let shape = if kind == Kind::Lot {
        closed(body, ["context", "operation", "kind", "fields", "initial"])
            && positive_quantity(&body["initial"])
    } else {
        closed(body, ["context", "operation", "kind", "fields"])
    };
    let fields = &body["fields"];
    shape
        && fields.get("name").is_some()
        && fields
            .as_object()
            .is_some_and(|map| map.values().all(|value| !value.is_null()))
        && changes(body, kind, fields)
}

fn stock<'a>(value: &Value, kind: Kind, record: &'a str) -> Option<Target<'a>> {
    if value == "archive" {
        return Some(Target::Existing(record));
    }
    if closed(value, ["split"]) {
        return (kind == Kind::Lot && positive_quantity(&value["split"]))
            .then_some(Target::Split(record));
    }
    let destination = if closed(value, ["from", "moveTo", "quantity"]) {
        id(&value["from"]).is_some() && id(&value["moveTo"]).is_some()
    } else {
        closed(value, ["allocateTo", "quantity"]) && id(&value["allocateTo"]).is_some()
    };
    (destination && positive_quantity(&value["quantity"])).then_some(Target::Existing(record))
}

fn target<'a>(request: Request<'a>, kind: Kind, body: &Value) -> Option<Target<'a>> {
    let Some(record) = request.record else {
        return create(body, kind).then_some(Target::New);
    };
    id(&body["record"])?;
    id(&body["revision"])?;
    match request.method {
        Method::Patch => {
            let keys = [
                "context",
                "operation",
                "kind",
                "record",
                "revision",
                "patch",
            ];
            (closed(body, keys) && changes(body, kind, &body["patch"]))
                .then_some(Target::Existing(record))
        }
        Method::Post => {
            if !closed(
                body,
                ["context", "operation", "record", "revision", "action"],
            ) {
                return None;
            }
            stock(&body["action"], kind, record)
        }
    }
}

/// Derives the receipt expectation from one checked request in the selected inventory.
pub(super) fn check<'a>(request: Request<'a>, kind: Kind, bytes: &[u8]) -> Option<Pending<'a>> {
    if matches!(kind, Kind::Definition | Kind::Location) {
        return None;
    }
    let body = decode(bytes)?;
    if !closed_context(&body) || !agrees(request, &body) {
        return None;
    }
    id(&body["operation"])?;
    Some(Pending {
        context: Context {
            instance: request.selected.instance,
            inventory: request.selected.inventory,
            generation: request.selected.generation,
        },
        operation: request.operation?,
        kind,
        target: target(request, kind, &body)?,
    })
}
```
