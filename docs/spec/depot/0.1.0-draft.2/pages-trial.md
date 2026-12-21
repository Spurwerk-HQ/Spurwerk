# Independent Rust trial for page recovery

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Conformance](checks.md) · [Joint comparison](comparison-checks.md)

## Read decisions

The input represents a validated [page](examples/page.json) or an expired
cursor. A subscription stands for one authorised pairing, inventory, filter,
generation and snapshot. Its serial identifies a dispatch even if an idle
refresh returns the same marker. Recheck access and the generation first.
A response to another dispatch cannot advance or expire this one.

Review page three of a snapshot or a batch of changes. Supply the earlier
markers from that batch, the current read and the number of pages still
available including this one. The example uses limits of four and three
pages per batch. These are test inputs. A continuation must fit inside the
budget and cannot revisit a marker. A fixed snapshot watermark cannot
change. On a change page with a continuation follow that continuation.
Only the final page hands over to its `changesAfter` marker.

A fetch decision assumes that every item is durably saved or recorded as
a durable conflict. A volatile item holds progress. An expired cursor needs
a fresh authorised snapshot. A restored generation requires pairing again
and reconciliation. The example implements no persistence or transport.

## Reproduction

Use the [isolated package](authorisation-trial.md#reproduction) under the
owner's Rust 1.100.1 exception for this trial. Save the block below as
`tests/pages.rs`. Run the listed checks and the [comparison](comparison-checks.md)
in separate temporary build directories. On 21 December 2026 all three tests
passed on Windows x86-64. Eight changes to dispatch matching, watermark
checks, durability, cycle detection, budget, restore or withdrawal failed
at test time. The unchanged example then passed again.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local decisions for one decoded page of a synthetic inventory read.

#![cfg(test)]

use std::io::{self, Write};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Marker(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Read {
    Snapshot { from: Marker, fixed: Marker },
    Changes(Marker),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Subscription(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Dispatch {
    subscription: Subscription,
    serial: u64,
}

#[derive(Clone, Copy)]
enum Access {
    Current,
    Withdrawn,
    Restored,
}

#[derive(Clone, Copy)]
enum Local {
    Volatile,
    Committed,
    ConflictSaved,
}

#[derive(Clone, Copy)]
enum Reply {
    Gone,
    Page {
        next: Option<Marker>,
        after: Marker,
        local: Local,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Fetch(Read),
    Hold,
    Discard,
    Stop,
    PairAgain,
    Restart,
    Limit,
}

struct Batch<'a> {
    active: Dispatch,
    read: Read,
    earlier: &'a [Marker],
    remaining: usize,
}

impl Batch<'_> {
    fn review(&self, access: Access, request: Dispatch, reply: Reply) -> Outcome {
        match access {
            Access::Withdrawn => return Outcome::Stop,
            Access::Restored => return Outcome::PairAgain,
            Access::Current => {}
        }
        if request != self.active {
            return Outcome::Discard;
        }
        let Reply::Page { next, after, local } = reply else {
            return Outcome::Restart;
        };
        let current = match self.read {
            Read::Snapshot { from, fixed } => {
                if fixed != after {
                    return Outcome::Discard;
                }
                from
            }
            Read::Changes(from) => from,
        };
        if let Some(cursor) = next
            && (cursor == current || self.earlier.contains(&cursor))
        {
            return Outcome::Discard;
        }
        if self.remaining == 0 || (next.is_some() && self.remaining == 1) {
            return Outcome::Limit;
        }
        match local {
            Local::Volatile => Outcome::Hold,
            Local::Committed | Local::ConflictSaved => Outcome::Fetch(match (self.read, next) {
                (_, None) => Read::Changes(after),
                (Read::Snapshot { fixed, .. }, Some(from)) => Read::Snapshot { from, fixed },
                (Read::Changes(_), Some(from)) => Read::Changes(from),
            }),
        }
    }
}

const WATERMARK: Marker = Marker(30);
const PREVIOUS: Marker = Marker(31);
const HERE: Marker = Marker(32);
const MORE: Marker = Marker(33);
const LATER: Marker = Marker(34);
const ACTIVE: Dispatch = Dispatch {
    subscription: Subscription(1),
    serial: 3,
};

fn page(next: Option<Marker>, after: Marker, local: Local) -> Reply {
    Reply::Page { next, after, local }
}

fn marker(outcome: Outcome) -> io::Result<char> {
    match outcome {
        Outcome::Restart => Ok('X'),
        Outcome::Hold => Ok('H'),
        Outcome::Fetch(Read::Changes(WATERMARK)) => Ok('B'),
        Outcome::Fetch(Read::Changes(LATER)) => Ok('Z'),
        Outcome::Fetch(Read::Snapshot {
            from: MORE,
            fixed: WATERMARK,
        }) => Ok('N'),
        Outcome::Fetch(Read::Changes(MORE)) => Ok('C'),
        Outcome::Discard => Ok('R'),
        Outcome::Stop => Ok('D'),
        Outcome::PairAgain => Ok('G'),
        Outcome::Limit => Ok('L'),
        Outcome::Fetch(other) => Err(io::Error::other(format!("unexpected read {other:?}"))),
    }
}

#[test]
fn page_matrix() -> io::Result<()> {
    let late = Dispatch {
        serial: 2,
        ..ACTIVE
    };
    let other = Dispatch {
        subscription: Subscription(2),
        ..ACTIVE
    };
    let replies = [
        Reply::Gone,
        page(None, WATERMARK, Local::Volatile),
        page(None, WATERMARK, Local::Committed),
        page(None, LATER, Local::ConflictSaved),
        page(Some(MORE), WATERMARK, Local::Committed),
        page(Some(MORE), LATER, Local::Committed),
        page(Some(HERE), WATERMARK, Local::Committed),
        page(Some(PREVIOUS), WATERMARK, Local::Committed),
    ];
    let mut trace = String::new();
    for (read, open, last) in [
        (
            Read::Snapshot {
                from: HERE,
                fixed: WATERMARK,
            },
            "XHBRNRRR",
            "XHBRLRRR",
        ),
        (Read::Changes(HERE), "XHBZCCRR", "XHBZLLRR"),
    ] {
        for (remaining, expected) in [(2, open), (1, last)] {
            let batch = Batch {
                active: ACTIVE,
                read,
                earlier: match read {
                    Read::Snapshot { .. } => &[PREVIOUS],
                    Read::Changes(_) => &[WATERMARK, PREVIOUS],
                },
                remaining,
            };
            for (access, request, want) in [
                (Access::Current, ACTIVE, expected),
                (Access::Withdrawn, ACTIVE, "DDDDDDDD"),
                (Access::Restored, ACTIVE, "GGGGGGGG"),
                (Access::Current, late, "RRRRRRRR"),
                (Access::Current, other, "RRRRRRRR"),
            ] {
                for (response, expected) in replies.into_iter().zip(want.chars()) {
                    let seen = marker(batch.review(access, request, response))?;
                    assert_eq!(seen, expected, "case {}", trace.len() + 1);
                    trace.push(seen);
                }
            }
        }
    }
    assert_eq!(trace.len(), 160);
    writeln!(io::stdout().lock(), "pages-v1 {trace}")
}

#[test]
fn unchanged_watermark_does_not_make_an_old_expiry_current() {
    let batch = Batch {
        active: ACTIVE,
        read: Read::Changes(WATERMARK),
        earlier: &[],
        remaining: 1,
    };
    assert_eq!(
        batch.review(
            Access::Current,
            ACTIVE,
            page(None, WATERMARK, Local::Committed)
        ),
        Outcome::Fetch(Read::Changes(WATERMARK))
    );
    let late = Dispatch {
        serial: 2,
        ..ACTIVE
    };
    assert_eq!(
        batch.review(Access::Current, late, Reply::Gone),
        Outcome::Discard
    );
}

#[test]
fn a_change_batch_cannot_return_to_its_initial_watermark() {
    let batch = Batch {
        active: ACTIVE,
        read: Read::Changes(HERE),
        earlier: &[WATERMARK, PREVIOUS],
        remaining: 2,
    };
    let cycle = page(Some(WATERMARK), LATER, Local::Committed);
    assert_eq!(
        batch.review(Access::Current, ACTIVE, cycle),
        Outcome::Discard
    );
}
```
