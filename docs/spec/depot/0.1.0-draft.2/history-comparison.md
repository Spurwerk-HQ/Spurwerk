# Comparing item and movement origins

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

## Cases

Follow the [operation visibility rules](fields.md#operation-visibility) for
[one wagon with two movements](examples/mixed-history.json). Two pairings
used the same operation number on different movements. Read the current
item first as a change by the second pairing, then as a local edit with
no originating pairing. Keep the revision fixed across independent cases.

For each origin, read as the first, second and an unrelated third pairing.
All three can read the item. Try history permission for neither principal,
the installation alone, the member alone and both. The item retains a name
even when history is absent. In each view compare the item and both
movements in that order. `I` represents `op17`, `-` an omitted operation and
`xx` withheld history. These markers exist only in the scratch package.

In each client give every reader a local receipt with the same target,
revision and number. Only the second reader in the first pass may confirm
the change. Check the same view without a receipt, with a different client,
with another reader, after revocation and across generations. Neither
movement can supply a missing item ID.

## Reproduction

Use the [isolated package](authorisation-trial.md#reproduction) and
[Depot test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/9380b17ebc49f72665008cec96a95b3216d5b71927c26811f1f933ed32345bd7/crates/inventory-policy/tests/operation_visibility.rs).
First [run both comparisons](comparison-checks.md#run-both-comparisons)
with the delivery, page and note examples in a fresh package. From the
Spurwerk root run the following in the same PowerShell 7.7.1 session.
It checks each view against the schema and compares all 72 markers with
Depot before creating `history.bin` once in the package root.

```powershell
$base = 'docs/spec/depot/0.1.0-draft.2'
$schema = Get-Content -Raw -LiteralPath (Join-Path $base 'exchange.json')
$fixture = Get-Content -Raw -LiteralPath (Join-Path $base 'examples/mixed-history.json')
if (!(Test-Json -Json $fixture -Schema $schema)) { throw 'Invalid example' }

function Get-HistoryMarker($Entry) {
    if (!$Entry.ContainsKey('operation')) { return '-' }
    if ($Entry.operation -cne 'op17') { throw 'Unexpected operation' }
    return 'I'
}

$rows = foreach ($origin in 'second', 'local') {
    foreach ($reader in 'first', 'second', 'third') {
        foreach ($scope in 'neither', 'installation', 'member', 'both') {
            $page = $fixture | ConvertFrom-Json -AsHashtable
            $item = $page.items[0]
            $moves = $item.fields.movements
            if ($page.items.Count -ne 1 -or $item.record -cne 'vehicle-17' -or
                $item.revision -cne 'r3' -or $moves.Count -ne 2 -or
                (Get-HistoryMarker $item) -cne '-' -or
                (Get-HistoryMarker $moves[0]) -cne 'I' -or
                (Get-HistoryMarker $moves[1]) -cne '-') { throw 'Unexpected history' }
            $item.fields.name = 'Unit 17'
            if ($reader -ceq $origin) { $item.operation = 'op17' }
            if ($scope -cne 'both') {
                $item.fields.Remove('movements')
            } else {
                if ($reader -cne 'first') { $moves[0].Remove('operation') }
                if ($reader -ceq 'second') { $moves[1].operation = 'op17' }
            }
            $json = ConvertTo-Json -InputObject $page -Depth 20 -Compress
            if (!(Test-Json -Json $json -Schema $schema)) { throw 'Invalid view' }
            $received = ($json | ConvertFrom-Json -AsHashtable).items[0]
            $id = Get-HistoryMarker $received
            if ($received.fields.ContainsKey('movements')) {
                $entries = $received.fields.movements
                $id + (Get-HistoryMarker $entries[0]) + (Get-HistoryMarker $entries[1])
            } else {
                $id + 'xx'
            }
        }
    }
}
$sample = Get-DepotTrace $depot operation_visibility mixed_history 'mixed-history-v1 ' @(
    '-p', 'spwk-depot-inventory-policy'
)
Write-DepotSample 'history.bin' $sample ($rows -join '')
```

Only after creating the sample, save the Rust block below as
`tests/delivery/history.rs` in the scratch package. Append a blank line
and these two lines to [`tests/delivery.rs`](delivery-trial.md).

```text
#[path = "delivery/history.rs"]
mod history;
```

From the package root repeat the [Cargo checks](authorisation-trial.md#reproduction).
The extra test uses the delivery journal with decoded synthetic values.
It opens no connection and accepts no external input.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Receipt decisions for decoded items with independently authorised movement history.

use std::time::Duration;

use super::{
    Change, Decision, EDIT, Generation, Journal, Method, Operation, Permission, Request, Review,
    Revision,
};

const SAMPLE: &[u8; 72] = include_bytes!("../../history.bin");
const MOVEMENT: Operation = Operation(17);
const CURRENT: Revision = Revision(3);

#[derive(Clone, Copy, Eq, PartialEq)]
enum Client {
    Desktop,
    Headless,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Reader {
    First,
    Second,
    Third,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Subscription {
    client: Client,
    reader: Reader,
}

#[derive(Clone, Copy)]
struct View {
    source: Subscription,
    item: Change,
    movements: Option<[Option<Operation>; 2]>,
}

#[derive(Debug)]
struct InvalidSample;

fn operation(marker: u8) -> Result<Option<Operation>, InvalidSample> {
    match marker {
        b'I' => Ok(Some(MOVEMENT)),
        b'-' => Ok(None),
        _ => Err(InvalidSample),
    }
}

fn view(source: Subscription, [item, first, second]: [u8; 3]) -> Result<View, InvalidSample> {
    Ok(View {
        source,
        item: Change {
            generation: EDIT.generation,
            target: EDIT.target,
            revision: CURRENT,
            operation: operation(item)?,
        },
        movements: match [first, second] {
            [b'x', b'x'] => None,
            [a, b] => Some([operation(a)?, operation(b)?]),
        },
    })
}

fn review(
    journal: &Journal,
    current: Subscription,
    reply: View,
    access: Permission,
) -> Option<Review> {
    if reply.source != current {
        return None;
    }
    Some(journal.review(reply.item, access))
}

fn with_receipt() -> Journal {
    let mut journal = Journal::new();
    assert_eq!(
        journal.attempt(EDIT, Permission::Granted, Duration::ZERO),
        Decision::Applied(Revision(2))
    );
    let movement = Request {
        operation: MOVEMENT,
        method: Method::Post,
        base: Revision(2),
        body: b"move",
        ..EDIT
    };
    assert_eq!(
        journal.attempt(movement, Permission::Granted, Duration::ZERO),
        Decision::Applied(CURRENT)
    );
    journal
}

#[test]
fn only_the_current_item_can_confirm_a_local_move() -> Result<(), InvalidSample> {
    for client in [Client::Desktop, Client::Headless] {
        let mut rows = SAMPLE.as_chunks::<3>().0.iter().copied();
        for origin in [Some(Reader::Second), None] {
            for reader in [Reader::First, Reader::Second, Reader::Third] {
                let current = Subscription { client, reader };
                let journal = with_receipt();
                for index in 0..4 {
                    let reply = view(current, rows.next().ok_or(InvalidSample)?)?;
                    let history = match reader {
                        Reader::First => [Some(MOVEMENT), None],
                        Reader::Second => [None, Some(MOVEMENT)],
                        Reader::Third => [None, None],
                    };
                    assert!(reply.movements == (index == 3).then_some(history));
                    let expected = if Some(reader) == origin {
                        Review::Confirmed
                    } else {
                        Review::Incoming
                    };
                    assert_eq!(
                        review(&journal, current, reply, Permission::Granted),
                        Some(expected)
                    );
                    let missing = if Some(reader) == origin {
                        Review::Reconcile
                    } else {
                        Review::Incoming
                    };
                    assert_eq!(
                        review(&Journal::new(), current, reply, Permission::Granted),
                        Some(missing)
                    );
                    check_scope(&journal, current, reply);
                }
                assert_eq!(journal.current(), CURRENT);
                assert_eq!(journal.commits.len(), 2);
            }
        }
        assert!(rows.next().is_none());
    }
    Ok(())
}

fn check_scope(journal: &Journal, current: Subscription, reply: View) {
    let peer = match current.client {
        Client::Desktop => Client::Headless,
        Client::Headless => Client::Desktop,
    };
    let other = match current.reader {
        Reader::First => Reader::Second,
        Reader::Second | Reader::Third => Reader::First,
    };
    for foreign in [
        Subscription {
            client: peer,
            ..current
        },
        Subscription {
            reader: other,
            ..current
        },
    ] {
        assert_eq!(review(journal, foreign, reply, Permission::Granted), None);
    }
    assert_eq!(
        review(journal, current, reply, Permission::Revoked),
        Some(Review::Denied)
    );
    let stale = View {
        item: Change {
            generation: Generation(2),
            ..reply.item
        },
        ..reply
    };
    assert_eq!(
        review(journal, current, stale, Permission::Granted),
        Some(Review::Reconcile)
    );
}
```

## Results

On 22 December 2026 on Windows x86-64 all 24 projections agreed. Across
desktop and headless the test checked 288 decisions. With matching local
receipts eight views confirmed the edit and 40 treated it as incoming.
Without receipts the same eight required reconciliation. A foreign client
or reader received no decision. Revocation denied access and a stale
generation required reconciliation.

Changing each marker separately, truncating the sample or extending it
gave 74 refusals before file creation. Three faulty client copies failed
the test when they ignored the client, ignored the reader or fell back
to a movement ID. The comparison covers the isolated decision model.
Product integration and the [publication checks](checks.md) remain separate.
