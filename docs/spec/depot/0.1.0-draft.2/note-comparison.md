# Reviewing a note after cursor expiry

> **Doc type:** Living spec — isolated comparison for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Field rules](fields.md) · [Explicit clear](examples/cleared.json) · [Conformance](checks.md) · [Comparison](comparison-checks.md#snapshot-notes)

The linked vehicle remains visible. Its last shared note is **Original**.
On cursor expiry start a fresh snapshot. A missing note gives the client
no new information. A visible `null` can propose removal of the local note.
Keep local work if the remote note matches the base or both parties made
the same edit. Otherwise propose a change only when the local note still
matches the base. Show competing changes for review under
[ADR-0029 rule 10](../../../adr/0029-spurwerk-depot-inventory-interface.md).

## Cases

Use the twelve decisions from the [Depot field trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/24d00d0330960253a5b926df64b9d857ddbb96eb4eef618b71ea19d260190736/crates/inventory-policy/tests/fields.rs).
With both note grants, read the cleared, original and revised versions.
Repeat without the member grant, without the installation grant, then
without either. The last nine replies omit the note. All retain the name.

| Snapshot note | Original locally | Different local edit | Cleared locally | Revised locally |
|---|---|---|---|---|
| Cleared (C) | C | X | K | X |
| Original (O) | K | K | K | K |
| Revised (R) | S | X | X | K |
| Omitted (-) | K | K | K | K |

**K** keeps local work. **C** proposes removal, **S** proposes the revised
value and **X** requires review. Run all 48 positions for the desktop
subscription, then repeat for headless. For each subscription the same
48 positions also run after withdrawal (**D**), restoration (**G**), a
late dispatch (**R**) and a reply for the peer subscription (**R**).
Use the [page decisions](pages-trial.md) before considering the note.
Keep progress on hold during review. No decision saves data, advances
a cursor or dispatches a change.

## Reproduction

Use the isolated Rust 1.100.1 [page trial](pages-trial.md#reproduction).
Create `tests/pages` and save this block as `tests/pages/notes.rs`.
Append a blank line followed by `#[path = "pages/notes.rs"]` and
`mod notes;` on separate lines in `tests/pages.rs`. Run the
[comparison](comparison-checks.md#snapshot-notes) to create the checked
`notes.bin` before compiling the page tests. These are decoded synthetic
values. JSON decoding, undo, persistence, the shipped clients and actual
connections require separate checks.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare a fresh snapshot with the last common note and local edits.

use std::io::{self, Write as _};

use super::{
    ACTIVE, Access, Batch, Dispatch, Local, Marker, Outcome, Read, Reply, Subscription, WATERMARK,
};

const NOTES: &[u8; 12] = include_bytes!("../../notes.bin");
const DESKTOP: Subscription = Subscription(2);
const HEADLESS: Subscription = Subscription(3);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Note {
    Original,
    LocalEdit,
    Revised,
}

#[derive(Clone, Copy)]
enum Projection {
    Omitted,
    Visible(Option<Note>),
}

impl Projection {
    fn from_sample(symbol: u8) -> io::Result<Self> {
        match symbol {
            b'-' => Ok(Self::Omitted),
            b'C' => Ok(Self::Visible(None)),
            b'O' => Ok(Self::Visible(Some(Note::Original))),
            b'R' => Ok(Self::Visible(Some(Note::Revised))),
            _ => Err(io::Error::other("unexpected note sample")),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
enum Review {
    Keep,
    Propose(Option<Note>),
    Conflict,
}

fn compare(base: Option<Note>, local: Option<Note>, incoming: Projection) -> Review {
    let Projection::Visible(remote) = incoming else {
        return Review::Keep;
    };
    if remote == base || remote == local {
        Review::Keep
    } else if local == base {
        Review::Propose(remote)
    } else {
        Review::Conflict
    }
}

fn snapshot(subscription: Subscription) -> Batch<'static> {
    let previous = Batch {
        active: ACTIVE,
        read: Read::Changes(WATERMARK),
        earlier: &[],
        remaining: 1,
    };
    assert_eq!(
        previous.review(Access::Current, ACTIVE, Reply::Gone),
        Outcome::Restart
    );
    Batch {
        active: Dispatch {
            subscription,
            serial: ACTIVE.serial + 1,
        },
        read: Read::Snapshot {
            from: Marker(1),
            fixed: WATERMARK,
        },
        earlier: &[],
        remaining: 1,
    }
}

fn review(step: Outcome, symbol: u8, local: Option<Note>) -> io::Result<char> {
    if step != Outcome::Hold {
        return super::marker(step);
    }
    let incoming = Projection::from_sample(symbol)?;
    match compare(Some(Note::Original), local, incoming) {
        Review::Keep => Ok('K'),
        Review::Conflict => Ok('X'),
        Review::Propose(None) => Ok('C'),
        Review::Propose(Some(Note::Revised)) => Ok('S'),
        Review::Propose(Some(_)) => Err(io::Error::other("wrong proposal")),
    }
}

#[test]
fn snapshot_notes() -> io::Result<()> {
    let mut trace = String::new();
    for (client, peer) in [(DESKTOP, HEADLESS), (HEADLESS, DESKTOP)] {
        let batch = snapshot(client);
        let other = Dispatch {
            subscription: peer,
            ..batch.active
        };
        let late = Dispatch {
            serial: ACTIVE.serial,
            ..batch.active
        };
        for (access, request) in [
            (Access::Current, batch.active),
            (Access::Withdrawn, batch.active),
            (Access::Restored, batch.active),
            (Access::Current, late),
            (Access::Current, other),
        ] {
            let reply = super::page(None, WATERMARK, Local::Volatile);
            let step = batch.review(access, request, reply);
            for &symbol in NOTES {
                for local in [
                    Some(Note::Original),
                    Some(Note::LocalEdit),
                    None,
                    Some(Note::Revised),
                ] {
                    trace.push(review(step, symbol, local)?);
                }
            }
        }
    }
    writeln!(io::stdout().lock(), "note-review-v1 {trace}")
}

#[test]
fn an_omission_cannot_clear_a_saved_note() {
    let base = Some(Note::Original);
    assert_eq!(compare(base, base, Projection::Omitted), Review::Keep);
    assert_eq!(
        compare(base, base, Projection::Visible(None)),
        Review::Propose(None)
    );
    assert_eq!(
        compare(base, Some(Note::LocalEdit), Projection::Visible(None)),
        Review::Conflict
    );
}
```
