# Confirmation with a full queue

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Conformance](checks.md) · [Save trial](save-trial.md)

## Decisions

Exercise [ADR-0029 rules 10 and 12](../../../adr/0029-spurwerk-depot-inventory-interface.md)
in two independent runs with one Collection and one inventory each. Use
desktop first, then headless. Each has 100 explicitly approved edits
awaiting confirmation. Keep the queue separate from the server journal.

| Event | Decision |
|---|---|
| Save an unmarked edit at capacity | Retain the local value. |
| Attempt to add a new approved edit at capacity | Report a full queue and keep the original entries intact. |
| Present an existing operation again | Retain the existing entry. Reject changed bytes, target or base under its key. |
| Retry a saved edit | Check the original scope, generation, permissions and retry budget even at capacity. |
| No reply, stale generation, changed rights or mismatched result | Keep the entry. A query for an unrelated operation cannot even start a read. |
| Matching reply without a matching durable result | Keep the entry. |
| Matching reply and matching durable result | Retire that entry exactly once. One new approved edit can take its place. |

The editor holds one local value in memory. An explicit Collection save
has already succeeded when the editor checks admission. The recorded
receipt represents the caller's evidence that it durably applied the
corresponding result. The trial models no disk writes, restart, group
approval, request scheduling or scope across multiple inventories.
No real transport or credentials are involved.

## Reproduction

Use the [read-only outcome trial](outcome-comparison.md#reproduction)
in the same isolated Rust 1.100.1 scratch package. Save the Rust block
below as `tests/save/queue.rs`. In `tests/save/outcome.rs` append a blank
line followed by `#[path = "queue.rs"]` and `mod queue;` on separate
lines. Repeat the [package checks](authorisation-trial.md#reproduction).

In the same PowerShell 7.7.1 session use the [comparison functions](comparison-checks.md#run-both-comparisons)
to compare both clients with the [Depot journal](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/f276eaf974527d0db07938d9b6102f8594a113ea7729c871bd86327cbc4614da/crates/inventory-policy/tests/outcome.rs).
Each client uses operation numbers 1 to 100. Return odd numbers first
in ascending order, then even numbers in descending order. Each synthetic
triple encodes the operation, record and committed revision using three
digits each. The 200 triples must agree at all 1,800 positions with the
independently built reference. This encoding stays local to the test.

```powershell
$case = 'full_queue_outcomes'
$client = Get-DepotTrace $trial save "outcome::queue::$($case)" 'queue-v1 ' @()
$service = Get-DepotTrace $depot outcome $case 'queue-v1 ' @('-p', 'spwk-depot-inventory-policy')
$numbers = @(1..100 | Where-Object { $_ % 2 -eq 1 }) + @(100..1 | Where-Object { $_ % 2 -eq 0 })
$expected = foreach ($offset in 0, 100) {
    foreach ($number in $numbers) {
        '{0:D3}{1:D3}009' -f $number, ($number + $offset)
    }
}
Assert-DepotTraces $case $client $service ($expected -join '')
```

On 22 December 2026 the unbounded trial accepted edit 101. With the
limit in place all four queue cases passed alongside the 17 authorisation,
save and outcome cases on Windows x86-64. All 200 triples agreed with
Depot. Thirteen temporary changes to capacity, local saving, identity,
durability or removal failed at test time. The original passed again.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded admission and durable acknowledgement of saved edits.

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::time::Duration;

use super::{
    Access, Binding, COMMITTED, Change, Decision, Delivery, FIRST, Failure, HEADLESS, OWNER,
    Operation, Pending, Query, RESTORED, Receipt, Record, Revision, granted,
};
use crate::{Action, Save, save};

const LIMIT: u8 = 100;
const APPROVAL: &[Action] = &[Action::Mark, Action::Approve];

#[derive(Debug, Eq, PartialEq)]
enum Admission {
    Added,
    Duplicate,
    Changed,
    Full,
}

#[derive(Default)]
struct Queue(Vec<Pending>);

impl Queue {
    fn admit(&mut self, pending: Pending) -> Admission {
        let change = pending.0;
        if let Some(existing) = self.0.iter().find(|entry| {
            let other = entry.0;
            other.binding == change.binding
                && other.generation == change.generation
                && other.operation == change.operation
        }) {
            return if existing == &pending {
                Admission::Duplicate
            } else {
                Admission::Changed
            };
        }
        if self.0.len() >= usize::from(LIMIT) {
            return Admission::Full;
        }
        self.0.push(pending);
        Admission::Added
    }

    fn settle(
        &mut self,
        request: Query,
        before: Access,
        read: impl FnOnce() -> (Access, Option<Receipt>),
        recorded: Option<Receipt>,
    ) -> Option<Revision> {
        let index = self
            .0
            .iter()
            .position(|entry| Query::from(entry) == request)?;
        let Decision::Review(revision) = request.review(before, read) else {
            return None;
        };
        let saved = recorded?;
        if saved.source != request || saved.revision != revision {
            return None;
        }
        self.0.remove(index);
        Some(revision)
    }
}

struct Editor {
    saved: Change,
    queue: Queue,
}

impl Editor {
    fn save_collection(&mut self, change: Change, actions: &[Action]) -> Option<Admission> {
        self.saved = change;
        save(change, actions, Save::Collection).map(|pending| self.queue.admit(pending))
    }
}

fn edit(binding: Binding, number: u8) -> Change {
    let record = if binding == OWNER {
        number
    } else {
        LIMIT + number
    };
    Change {
        binding,
        operation: Operation(number),
        record: Record(record),
        ..FIRST
    }
}

fn approved(change: Change) -> Result<Pending, &'static str> {
    save(change, APPROVAL, Save::Collection).ok_or("missing approved edit")
}

fn filled(owner: Binding) -> Result<Queue, &'static str> {
    let mut queue = Queue::default();
    for number in 1..=LIMIT {
        assert_eq!(
            queue.admit(approved(edit(owner, number))?),
            Admission::Added
        );
    }
    Ok(queue)
}

#[test]
fn full_queue_keeps_local_work_and_existing_retries() -> Result<(), &'static str> {
    for owner in [OWNER, HEADLESS] {
        let extra = edit(owner, LIMIT + 1);
        let mut editor = Editor {
            saved: extra,
            queue: filled(owner)?,
        };
        let local = Change {
            bytes: b"local edit",
            ..extra
        };
        assert_eq!(editor.save_collection(local, &[]), None);
        assert_eq!(editor.saved, local);
        assert_eq!(
            editor.save_collection(local, APPROVAL),
            Some(Admission::Full)
        );
        assert_eq!(editor.saved, local);
        let queue = &mut editor.queue;
        let first = edit(owner, 1);
        assert_eq!(queue.admit(approved(first)?), Admission::Duplicate);
        for changed in [
            Change {
                bytes: b"different edit",
                ..first
            },
            Change {
                record: extra.record,
                ..first
            },
            Change {
                base: COMMITTED,
                ..first
            },
        ] {
            assert_eq!(queue.admit(approved(changed)?), Admission::Changed);
        }
        assert_eq!(queue.0.len(), usize::from(LIMIT));
        for (pending, number) in queue.0.iter().zip(1..=LIMIT) {
            let original = edit(owner, number);
            let failure = Failure::Temporary {
                earliest: Duration::ZERO,
            };
            assert_eq!(
                pending.retry(Some(owner), FIRST.generation, failure, 0, Duration::ZERO),
                Delivery::Send(original)
            );
            assert_eq!(pending.review(None, FIRST.generation), Delivery::Stop);
            assert_eq!(pending.review(Some(owner), RESTORED), Delivery::Reconcile);
        }
    }
    Ok(())
}

#[test]
fn one_confirmed_edit_releases_exactly_one_place() -> Result<(), &'static str> {
    for (owner, peer) in [(OWNER, HEADLESS), (HEADLESS, OWNER)] {
        let mut queue = filled(owner)?;
        let query = Query::from(&approved(edit(owner, 1))?);
        let receipt = Receipt {
            source: query,
            revision: COMMITTED,
        };
        let current = granted(owner, FIRST.generation);
        let foreign = Receipt {
            source: Query {
                binding: peer,
                ..query
            },
            ..receipt
        };
        let wrong = Receipt {
            revision: FIRST.base,
            ..receipt
        };
        let proof = Some(receipt);
        for (after, reply, durable) in [
            (current, None, proof),
            (current, Some(foreign), proof),
            (Access::MemberLost, proof, proof),
            (Access::InstallationLost, proof, proof),
            (granted(owner, RESTORED), proof, proof),
            (current, proof, None),
            (current, proof, Some(foreign)),
            (current, proof, Some(wrong)),
        ] {
            assert_eq!(
                queue.settle(query, current, || (after, reply), durable),
                None
            );
            assert_eq!(queue.0.len(), usize::from(LIMIT));
        }
        let lookup = || (current, proof);
        assert_eq!(queue.settle(query, current, lookup, proof), Some(COMMITTED));
        let mut queried = false;
        assert_eq!(
            queue.settle(
                query,
                current,
                || {
                    queried = true;
                    lookup()
                },
                proof
            ),
            None
        );
        assert!(!queried);
        assert_eq!(
            queue.admit(approved(edit(owner, LIMIT + 1))?),
            Admission::Added
        );
        assert_eq!(
            queue.admit(approved(edit(owner, LIMIT + 2))?),
            Admission::Full
        );
    }
    Ok(())
}

#[test]
fn foreign_queries_cannot_release_an_entry_with_the_same_number() -> Result<(), &'static str> {
    for (owner, peer) in [(OWNER, HEADLESS), (HEADLESS, OWNER)] {
        let mut queue = filled(owner)?;
        let first = Query::from(&approved(edit(owner, 1))?);
        for source in [
            Query {
                binding: peer,
                ..first
            },
            Query {
                generation: RESTORED,
                ..first
            },
            Query {
                record: Record(LIMIT),
                ..first
            },
        ] {
            let rights = granted(source.binding, source.generation);
            let receipt = Some(Receipt {
                source,
                revision: COMMITTED,
            });
            let mut consulted = false;
            let read = || {
                consulted = true;
                (rights, receipt)
            };
            assert_eq!(queue.settle(source, rights, read, receipt), None);
            assert!(!consulted);
            assert_eq!(queue.0.len(), usize::from(LIMIT));
        }
    }
    Ok(())
}

#[test]
fn full_queue_outcomes() -> io::Result<()> {
    let mut trace = String::new();
    for owner in [OWNER, HEADLESS] {
        let mut queue = filled(owner).map_err(io::Error::other)?;
        let current = granted(owner, FIRST.generation);
        let numbers = 1..=LIMIT;
        let odd = numbers.clone().filter(|n| n % 2 == 1);
        let even = numbers.rev().filter(|n| n % 2 == 0);
        for number in odd.chain(even) {
            let candidate = approved(edit(owner, number)).map_err(io::Error::other)?;
            let source = Query::from(&candidate);
            let result = Some(Receipt {
                source,
                revision: COMMITTED,
            });
            let revision = queue
                .settle(source, current, || (current, result), result)
                .ok_or_else(|| io::Error::other("missing confirmation"))?;
            write!(
                trace,
                "{:03}{:03}{:03}",
                source.operation.0, source.record.0, revision.0
            )
            .map_err(io::Error::other)?;
        }
        assert_eq!(queue.0.len(), 0);
    }
    writeln!(io::stdout().lock(), "queue-v1 {trace}")
}
```
