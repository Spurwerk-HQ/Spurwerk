# Independent Rust trial for explicit Collection saves

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Delivery](delivery-checks.md) · [Conformance](checks.md)

[ADR-0029 rule 10](../../../adr/0029-spurwerk-depot-inventory-interface.md)
distinguishes a local save from pending delivery and acknowledgement.
Evaluate one candidate from a list of changes. Marking selects it for
review. Approval represents confirmation of that exact entry as part of
the displayed list. This example starts a replacement entry unmarked.
Restoring previous bytes does not revive approval.

Only a successful explicit Collection save can produce a pending entry.
That includes a manual Project save which also saved the Collection.
`ProjectOnly` excludes the Collection. The result carries the original
scope, operation, target, base and bytes. A pending entry never proves
that Depot has applied the change.

For each delivery decision the caller supplies the currently authorised
binding for the exact change. Missing permission stops the request. A
revoked grant cannot supply that binding again. Test each changed identity
independently, even when two pending operations share a numeric ID. After
restore require fresh pairing and reconciliation before a new decision.
The example returns a decision only. It does not write a Collection, store
credentials, check transport or send requests. Test crashes and actual
queue recovery separately on both products.

On 21 December 2026 five tests passed on Windows x86-64. Six temporary
faults failed the tests. They allowed approval without selection, ignored
deselection, preserved approval after editing, accepted any binding,
inverted the generation check or treated autosave as an explicit save.

## Reproduction

On 21 December 2026 @greluc extended the Rust 1.100.1 exception to this
isolated trial. O-76 and the main workspace remain unchanged. Prepare the
[dependency-free scratch package](authorisation-trial.md#reproduction).
Save the following block as `tests/save.rs` in that directory. Run the
format, test, Clippy and documentation commands there. Stop on any error.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Approval and delivery checks for synthetic Collection changes.

#![cfg(test)]

use Action::{Approve, Edit, Mark, Unmark};
use Delivery::{Reconcile, Send, Stop};
use Save::{Autosave, Collection, Failed, ProjectOnly, ProjectWithCollection};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Instance(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Inventory(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct User(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Installation(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Grant(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Generation(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Operation(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Revision(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Record(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Binding {
    instance: Instance,
    inventory: Inventory,
    user: User,
    installation: Installation,
    grant: Grant,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Change {
    binding: Binding,
    generation: Generation,
    operation: Operation,
    record: Record,
    base: Revision,
    bytes: &'static [u8],
}

#[derive(Clone, Copy)]
enum Action {
    Mark,
    Unmark,
    Approve,
    Edit(Change),
}

#[derive(Clone, Copy, Debug)]
enum Save {
    Autosave,
    ProjectOnly,
    Failed,
    Collection,
    ProjectWithCollection,
}

#[derive(Debug, Eq, PartialEq)]
enum Delivery {
    Stop,
    Reconcile,
    Send(Change),
}

enum Review {
    Local,
    Selected,
    Confirmed,
}

#[derive(Debug, Eq, PartialEq)]
struct Pending(Change);

fn save(mut change: Change, actions: &[Action], mode: Save) -> Option<Pending> {
    let mut review = Review::Local;
    for action in actions {
        review = match action {
            Mark => Review::Selected,
            Unmark => Review::Local,
            Approve => match review {
                Review::Local => Review::Local,
                Review::Selected | Review::Confirmed => Review::Confirmed,
            },
            Edit(replacement) => {
                change = *replacement;
                Review::Local
            }
        };
    }
    match (mode, review) {
        (Collection | ProjectWithCollection, Review::Confirmed) => Some(Pending(change)),
        (Autosave | ProjectOnly | Failed, _) | (_, Review::Local | Review::Selected) => None,
    }
}

impl Pending {
    fn review(&self, authorised: Option<Binding>, current: Generation) -> Delivery {
        if authorised != Some(self.0.binding) {
            Stop
        } else if current != self.0.generation {
            Reconcile
        } else {
            Send(self.0)
        }
    }
}

const OWNER: Binding = Binding {
    instance: Instance(1),
    inventory: Inventory(2),
    user: User(3),
    installation: Installation(4),
    grant: Grant(5),
};

const FIRST: Change = Change {
    binding: OWNER,
    generation: Generation(6),
    operation: Operation(7),
    record: Record(17),
    base: Revision(8),
    bytes: b"first edit",
};

#[test]
fn explicit_saves_require_both_marking_and_confirmation() {
    for mode in [Collection, ProjectWithCollection] {
        for actions in [
            &[][..],
            &[Mark],
            &[Approve],
            &[Approve, Mark],
            &[Mark, Approve, Unmark],
            &[Mark, Approve, Unmark, Mark],
        ] {
            assert_eq!(save(FIRST, actions, mode), None, "{mode:?}");
        }
        assert_eq!(save(FIRST, &[Mark, Approve], mode), Some(Pending(FIRST)));
    }
}

#[test]
fn saving_without_a_durable_collection_never_queues_work() {
    for mode in [Autosave, ProjectOnly, Failed] {
        assert_eq!(save(FIRST, &[Mark, Approve], mode), None, "{mode:?}");
    }
}

#[test]
fn editing_and_reverting_cannot_restore_an_old_approval() {
    let second = Change {
        bytes: b"second edit",
        ..FIRST
    };
    assert_eq!(
        save(FIRST, &[Mark, Approve, Edit(second)], Collection),
        None
    );
    assert_eq!(
        save(
            FIRST,
            &[Mark, Approve, Edit(second), Edit(FIRST)],
            Collection
        ),
        None
    );
    let actions = [Mark, Approve, Edit(second), Mark, Approve];
    assert_eq!(save(FIRST, &actions, Collection), Some(Pending(second)));
}

#[test]
fn one_approved_entry_does_not_authorise_its_neighbour() {
    let other = Change {
        operation: Operation(9),
        record: Record(18),
        bytes: b"other edit",
        ..FIRST
    };
    let selected = save(FIRST, &[Mark, Approve], Collection);
    let unselected = save(other, &[Approve], Collection);
    assert_eq!([selected, unselected], [Some(Pending(FIRST)), None]);
}

#[test]
fn a_saved_operation_cannot_move_to_another_grant_or_generation() -> Result<(), &'static str> {
    let peer = Binding {
        grant: Grant(9),
        ..OWNER
    };
    let other = Change {
        binding: peer,
        bytes: b"other edit",
        ..FIRST
    };
    let (Some(first), Some(second)) = (
        save(FIRST, &[Mark, Approve], Collection),
        save(other, &[Mark, Approve], ProjectWithCollection),
    ) else {
        return Err("both approved saves must produce pending operations");
    };
    for changed in [
        peer,
        Binding {
            instance: Instance(9),
            ..OWNER
        },
        Binding {
            inventory: Inventory(9),
            ..OWNER
        },
        Binding {
            user: User(9),
            ..OWNER
        },
        Binding {
            installation: Installation(9),
            ..OWNER
        },
    ] {
        assert_eq!(first.review(Some(changed), FIRST.generation), Stop);
    }
    assert_eq!(first.review(None, FIRST.generation), Stop);
    assert_eq!(first.review(None, Generation(7)), Stop);
    assert_eq!(first.review(Some(OWNER), Generation(7)), Reconcile);
    assert_eq!(second.review(Some(OWNER), other.generation), Stop);
    assert_eq!(second.review(Some(peer), other.generation), Send(other));
    Ok(())
}
```
