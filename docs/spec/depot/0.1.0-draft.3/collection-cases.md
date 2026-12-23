# Recover a Collection with a full queue

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Pairing recovery](recovery-checks.md) · [Single-record cases](recovery-cases.md)

## Local state

Corrected 2026-12-23. The single-value editor could reconsider just
one of 100 distinct records after disconnecting. A queue represents
pending deliveries. It cannot supply the latest saved values because
they can change locally after approval or stay local altogether.

For each client fill the old queue with 100 approved edits. Save a newer
description for each record and one more local description. Disconnect
and pair again under a fresh grant. Check all 101 values, an empty new
queue and separate review of each selected record. Try a mismatched
snapshot, lost access, an unapproved edit and reusing a neighbour's
operation number. Check that the local correction survives.

The full run approves the 100 records in reverse order. A further
approval encounters the queue limit. Check each receipt against both
the current pairing and a retired one. The final local record count
stays at 101. The tests use static synthetic descriptions and serial
events in memory. They cover neither atomic saving of the entire list
nor recovery of stored data after a crash. See the [separate interruption
trial](restart-checks.md) for a writer exiting during a save.

## Test module

Follow the [scratch setup](recovery-checks.md#reproduction). Save this
block as `tests/save/collection_cases.rs` alongside the other tests.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Retain saved values independently of a retired queue.

use std::fmt::Write as _;
use std::io::{self, Write as _};

use super::super::{
    self as queue, APPROVAL, Admission, COMMITTED, HEADLESS, LIMIT, OWNER, Query, Queue, Receipt,
};
use super::{Dispatch, End, Evidence, Linked, Pairing, Profile, Session, Snapshot};
use crate::{Action, Binding, Change, FIRST, Grant, Operation, Save};

const OLD: Pairing = Pairing(1);
const FRESH: Pairing = Pairing(2);

fn reconnect(binding: Binding) -> Result<Linked, &'static str> {
    let current = Session {
        pairing: FRESH,
        profile: Profile::Bound,
        binding,
        generation: FIRST.generation,
    };
    let previous = Session {
        pairing: OLD,
        binding: Binding {
            grant: Grant(27),
            ..binding
        },
        ..current
    };
    let mut linked = Linked {
        current: previous,
        saved: Vec::new(),
        queue: Queue::default(),
    };
    for number in 1..=LIMIT {
        let saved = queue::edit(binding, number);
        let older = Change {
            binding: previous.binding,
            bytes: b"earlier value",
            operation: Operation(LIMIT + number),
            ..saved
        };
        linked.remember(older.record, older.bytes);
        assert_eq!(
            linked.queue.admit(queue::approved(older)?),
            Admission::Added
        );
        linked.remember(saved.record, saved.bytes);
    }
    let local = queue::edit(binding, LIMIT + 1);
    linked.remember(local.record, b"local only");
    let retained = linked.end(End::Disconnect);
    let Ok(restored) = retained.reconnect(current) else {
        return Err("valid pairing rejected");
    };
    assert_eq!(restored.saved.len(), usize::from(LIMIT) + 1);
    assert_eq!(restored.queue.0.len(), 0);
    Ok(restored)
}

fn snapshot(source: Session, change: Change) -> Snapshot {
    Snapshot {
        source,
        record: change.record,
        revision: change.base,
        remote: b"remote value",
    }
}

#[test]
fn separate_selection_for_each_saved_record() -> Result<(), &'static str> {
    for owner in [OWNER, HEADLESS] {
        let mut linked = reconnect(owner)?;
        let first = queue::edit(owner, 1);
        let last = queue::edit(owner, LIMIT);
        let local = queue::edit(owner, LIMIT + 1);
        linked.remember(first.record, b"corrected");
        let first = Change {
            bytes: b"corrected",
            ..first
        };
        let one = snapshot(linked.current, first);
        let other = snapshot(linked.current, last);
        assert!(linked.compare(first.record, other).is_none());
        let same = Snapshot {
            remote: first.bytes,
            ..one
        };
        assert!(linked.compare(first.record, same).is_none());
        for (now, actions) in [
            (Some(other), APPROVAL),
            (None, APPROVAL),
            (Some(one), &[Action::Mark][..]),
        ] {
            let review = linked.compare(first.record, one).ok_or("lost first")?;
            assert_eq!(
                review.save(now, first.operation, actions, Save::Collection),
                None
            );
        }
        let review = linked.compare(first.record, one).ok_or("lost correction")?;
        assert_eq!(
            review.save(Some(one), first.operation, APPROVAL, Save::Collection),
            Some(Admission::Added)
        );
        let review = linked.compare(last.record, other).ok_or("lost last")?;
        assert_eq!(
            review.save(Some(other), first.operation, APPROVAL, Save::Collection),
            Some(Admission::Changed)
        );
        let review = linked.compare(last.record, other).ok_or("lost last")?;
        assert_eq!(
            review.save(Some(other), last.operation, &[], Save::Collection),
            None
        );
        assert_eq!(linked.queue.0, [queue::approved(first)?]);
        let local_view = snapshot(linked.current, local);
        let review = linked
            .compare(local.record, local_view)
            .ok_or("lost local edit")?;
        assert_eq!(review.local, b"local only");
    }
    Ok(())
}

fn fill(linked: &mut Linked) -> Result<(), &'static str> {
    for number in (1..=LIMIT).rev() {
        let change = queue::edit(linked.current.binding, number);
        let view = snapshot(linked.current, change);
        let review = linked.compare(change.record, view).ok_or("missing value")?;
        assert_eq!(
            review.save(
                Some(view),
                change.operation,
                APPROVAL,
                Save::ProjectWithCollection
            ),
            Some(Admission::Added)
        );
        assert_eq!(linked.queue.0.last(), Some(&queue::approved(change)?));
    }
    let extra = queue::edit(linked.current.binding, LIMIT + 1);
    let view = snapshot(linked.current, extra);
    let review = linked
        .compare(extra.record, view)
        .ok_or("missing local edit")?;
    assert_eq!(
        review.save(Some(view), extra.operation, APPROVAL, Save::Collection),
        Some(Admission::Full)
    );
    Ok(())
}

#[test]
fn recovered_outcomes() -> io::Result<()> {
    let mut trace = String::new();
    for owner in [OWNER, HEADLESS] {
        let mut linked = reconnect(owner).map_err(io::Error::other)?;
        fill(&mut linked).map_err(io::Error::other)?;
        let active = Some(linked.current);
        let odd = (1..=LIMIT).step_by(2);
        let even = (1..=LIMIT).rev().step_by(2);
        for number in odd.chain(even) {
            let approved = queue::approved(queue::edit(owner, number)).map_err(io::Error::other)?;
            let source = Query::from(&approved);
            let sent = Dispatch {
                pairing: FRESH,
                query: source,
            };
            let current = Evidence {
                pairing: FRESH,
                receipt: Receipt {
                    source,
                    revision: COMMITTED,
                },
            };
            let stale = Evidence {
                pairing: OLD,
                ..current
            };
            assert_eq!(linked.settle(active, sent, stale, current), None);
            assert_eq!(linked.settle(active, sent, current, stale), None);
            let revision = linked
                .settle(active, sent, current, current)
                .ok_or_else(|| io::Error::other("missing result"))?;
            assert_eq!(linked.settle(active, sent, current, current), None);
            write!(
                trace,
                "{:03}{:03}{:03}",
                source.operation.0, source.record.0, revision.0
            )
            .map_err(io::Error::other)?;
        }
        assert_eq!(linked.queue.0.len(), 0);
        assert_eq!(linked.saved.len(), usize::from(LIMIT) + 1);
    }
    writeln!(io::stdout().lock(), "queue-v1 {trace}")
}
```

## Journal comparison

Run the [full queue comparison](../0.1.0-draft.2/queue-comparison.md#reproduction)
in the same session immediately before this block. Use the reviewed
[Depot journal](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/0d8bb218c135b7ab18a9e7214d5d6f9614a29337f6ba8ebad2f05830145db89d/crates/inventory-policy/tests/outcome.rs).
Reuse its service trace and the independent expected order. Each triple
holds the operation, record and revision. The comparison covers receipt
selection after a fresh save. The service has no view of the local
review, the retired queue or the pairing serial.

```powershell
$case = 'outcome::queue::recovery::collection_cases::recovered_outcomes'
$recovered = Get-DepotTrace $trial save $case 'queue-v1 ' @()
if ($expected.Count -ne 200) { throw 'Queue coverage' }
Assert-DepotTraces $case $recovered $service ($expected -join '')
```

On 23 December 2026 both clients agreed with Depot on all 200 triples
on Windows x86-64. All 27 tests passed under Rust 1.100.1. Twelve
temporary changes failed the tests. They dropped or misassigned local
values, reused a pairing, ignored the reviewed record or source,
accepted stale results or bypassed selection and queue retention.
The intact copy passed again.
