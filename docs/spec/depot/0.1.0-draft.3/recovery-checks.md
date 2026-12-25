# Review after a fresh Depot pairing

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-25.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Migration](README.md#migration) · [Test cases](recovery-cases.md) · [Offline checks](checks.md)

## Local decisions

Apply [ADR-0050 rule 11](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md)
and [ADR-0029 rules 10 and 12](../../../adr/0029-spurwerk-depot-inventory-interface.md)
to deliberately saved descriptions. An upgrade from draft.2, key loss,
disconnection, restore or move ends the pairing. Discard its queue.
Retain each record's latest saved value and enough identity to compare
it with a new snapshot. These values carry no approval, retry counter or
operation number. A refused pairing leaves them available for another
attempt.

1. The caller supplies a freshly verified pairing and an authorised
   snapshot. In this example a local serial identifies the pairing.
   Allocate a new serial on every pairing. Never reuse one while its
   work or replies can reappear. The serial is local to the test and
   adds no field to D7.
2. Check the same instance, inventory, user and record. The restore case
   needs a new generation. The move case uses a new installation.
   If Depot already holds the same value there is nothing to send.
   Otherwise compare the local value with the current remote value.
3. At confirmation, supply the latest authorised snapshot or `None` if
   rights were lost. Reject any difference from the reviewed snapshot.
   The user marks and approves the exact change again. Only an explicit
   successful Collection save can admit the reviewed edit to a fresh queue.
   Use the new binding and reviewed revision. A failed review or save
   leaves the retained edit available locally.
4. Match the pairing on dispatch, receipt and durable local result to
   the active session before the existing queue checks the original query,
   record and revision. The caller tracks this association on the local
   request and completion paths. A response cannot choose its own serial.

The trial uses one saved description per record. Review borrows the
queue exclusively, so an edit or a second pairing cannot intervene
between comparison and confirmation. Apply each decision from the
approved list to its own record. No decision approves a neighbour.
A missing review never deletes the local value. Test concurrent updates,
group persistence, [process interruption](restart-checks.md), key disposal
and real revocation separately. Never infer the outcome of an uncertain
stock movement from equal field values.

## Reproduction

Use the approved Rust 1.101.0 scratch package in a fresh directory
outside both repositories. Follow the [save trial](../0.1.0-draft.2/save-trial.md#reproduction),
[original outcomes](../0.1.0-draft.2/outcome-comparison.md#reproduction)
and [queue setup](../0.1.0-draft.2/queue-comparison.md#reproduction).
Use only those three decoded save modules and the six base tests.
The [Depot outcome test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/0d8bb218c135b7ab18a9e7214d5d6f9614a29337f6ba8ebad2f05830145db89d/crates/inventory-policy/tests/outcome.rs)
supplies the 125 checked bytes for the outcome module. No wire reader
or other dependencies are needed.

Append a blank line and these two lines to `tests/save/queue.rs`.

```rust,ignore
#[path = "recovery.rs"]
mod recovery;
```

Save the following block as `tests/save/recovery.rs`. Add the
[single-record tests](recovery-cases.md#test-module) and the
[Collection tests](collection-cases.md#test-module) before running Cargo.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local review and isolation of descriptive edits after fresh pairing.

use super::{Admission, Query, Queue, Receipt};
use crate::{Action, Binding, Change, Generation, Operation, Record, Revision, Save};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Pairing(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Profile {
    Bearer,
    Bound,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Session {
    pairing: Pairing,
    profile: Profile,
    binding: Binding,
    generation: Generation,
}

#[derive(Clone, Copy)]
enum End {
    Upgrade,
    LostKey,
    Disconnect,
    Restore,
    Move,
}

#[derive(Debug, Eq, PartialEq)]
struct Local {
    record: Record,
    value: &'static [u8],
}

struct Retained {
    previous: Session,
    reason: End,
    saved: Vec<Local>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Snapshot {
    source: Session,
    record: Record,
    revision: Revision,
    remote: &'static [u8],
}

struct Review<'a> {
    queue: &'a mut Queue,
    snapshot: Snapshot,
    local: &'static [u8],
}

#[derive(Clone, Copy)]
struct Dispatch {
    pairing: Pairing,
    query: Query,
}

#[derive(Clone, Copy)]
struct Evidence {
    pairing: Pairing,
    receipt: Receipt,
}

struct Linked {
    current: Session,
    saved: Vec<Local>,
    queue: Queue,
}

impl Linked {
    fn remember(&mut self, record: Record, value: &'static [u8]) {
        if let Some(item) = self.saved.iter_mut().find(|item| item.record == record) {
            item.value = value;
        } else {
            self.saved.push(Local { record, value });
        }
    }

    fn compare(&mut self, record: Record, snapshot: Snapshot) -> Option<Review<'_>> {
        if snapshot.source != self.current || snapshot.record != record {
            return None;
        }
        let local = self.saved.iter().find(|item| item.record == record)?.value;
        if snapshot.remote == local {
            return None;
        }
        Some(Review {
            queue: &mut self.queue,
            snapshot,
            local,
        })
    }

    fn end(self, reason: End) -> Retained {
        Retained {
            previous: self.current,
            reason,
            saved: self.saved,
        }
    }

    fn settle(
        &mut self,
        active: Option<Session>,
        dispatch: Dispatch,
        reply: Evidence,
        durable: Evidence,
    ) -> Option<Revision> {
        if active != Some(self.current)
            || dispatch.pairing != self.current.pairing
            || reply.pairing != dispatch.pairing
            || durable.pairing != dispatch.pairing
        {
            return None;
        }
        let access = super::granted(self.current.binding, self.current.generation);
        self.queue.settle(
            dispatch.query,
            access,
            || (access, Some(reply.receipt)),
            Some(durable.receipt),
        )
    }
}

impl Retained {
    fn reconnect(self, active: Session) -> Result<Linked, Self> {
        let old = self.previous.binding;
        let new = active.binding;
        let changed = match self.reason {
            End::Restore => active.generation != self.previous.generation,
            End::Move => new.installation != old.installation,
            End::Upgrade => self.previous.profile == Profile::Bearer,
            End::LostKey | End::Disconnect => true,
        };
        if !changed
            || active.profile != Profile::Bound
            || active.pairing <= self.previous.pairing
            || old.instance != new.instance
            || old.inventory != new.inventory
            || old.user != new.user
        {
            return Err(self);
        }
        Ok(Linked {
            current: active,
            saved: self.saved,
            queue: Queue::default(),
        })
    }
}

impl Review<'_> {
    fn save(
        self,
        authorised: Option<Snapshot>,
        operation: Operation,
        actions: &[Action],
        mode: Save,
    ) -> Option<Admission> {
        if authorised != Some(self.snapshot) {
            return None;
        }
        let source = self.snapshot.source;
        let saved = Change {
            binding: source.binding,
            generation: source.generation,
            operation,
            record: self.snapshot.record,
            base: self.snapshot.revision,
            bytes: self.local,
        };
        let pending = crate::save(saved, actions, mode)?;
        if pending.0 != saved {
            return None;
        }
        Some(self.queue.admit(pending))
    }
}

#[path = "recovery_cases.rs"]
mod cases;

#[path = "collection_cases.rs"]
mod collection_cases;
```
