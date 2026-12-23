# Review after a fresh Depot pairing

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Migration](README.md#migration) · [Test cases](recovery-cases.md) · [Offline checks](checks.md)

## Local decisions

Apply [ADR-0050 rule 11](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md)
and [ADR-0029 rules 10 and 12](../../../adr/0029-spurwerk-depot-inventory-interface.md)
to one deliberately saved descriptive edit. An upgrade from draft.2, key
loss, disconnection, restore or move ends the pairing. Consume the old
editor with its queue. Retain the local value and enough identity to
compare it with a new snapshot. The retained value carries no approval,
retry counter or operation number.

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

The trial uses one edit per editor and a serial sequence of events. It
assumes a completed snapshot and an authorised view of the current
record. A missing review never deletes the local value. Test concurrent
updates, multiple retained edits, storage, crash recovery, key disposal
and real revocation separately. Never infer the outcome of an uncertain
stock movement from equal field values.

## Reproduction

Use the approved Rust 1.100.1 scratch package in a fresh directory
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
[test module](recovery-cases.md#test-module) before running Cargo.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local review and isolation of a descriptive edit after fresh pairing.

use super::{Admission, Editor, Query, Queue, Receipt};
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

struct Retained {
    previous: Session,
    reason: End,
    record: Record,
    local: &'static [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Snapshot {
    source: Session,
    record: Record,
    revision: Revision,
    remote: &'static [u8],
}

struct Review {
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
    editor: Editor,
}

impl Linked {
    fn end(self, reason: End) -> Retained {
        Retained {
            previous: self.current,
            reason,
            record: self.editor.saved.record,
            local: self.editor.saved.bytes,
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
        self.editor.queue.settle(
            dispatch.query,
            access,
            || (access, Some(reply.receipt)),
            Some(durable.receipt),
        )
    }
}

impl Retained {
    fn compare(&self, active: Session, snapshot: Snapshot) -> Option<Review> {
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
            || snapshot.source != active
            || snapshot.record != self.record
            || snapshot.remote == self.local
        {
            return None;
        }
        Some(Review {
            snapshot,
            local: self.local,
        })
    }
}

impl Review {
    fn save(
        self,
        authorised: Option<Snapshot>,
        operation: Operation,
        actions: &[Action],
        mode: Save,
    ) -> Option<Linked> {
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
        let mut queue = Queue::default();
        assert_eq!(queue.admit(pending), Admission::Added);
        Some(Linked {
            current: source,
            editor: Editor { saved, queue },
        })
    }
}

#[path = "recovery_cases.rs"]
mod cases;
```
