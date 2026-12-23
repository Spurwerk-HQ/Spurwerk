# Depot pairing recovery cases

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Migration](README.md#migration) · [Model and setup](recovery-checks.md#reproduction)

## Cases

Run all five transitions once for each of the desktop and headless
fixtures. Test the saved value, the current base and the single new
queue entry after an explicit Collection save or a Project save that
includes the Collection. Also try failed saves, Project-only saves,
autosaves, missing approval and edited bytes.

The key loss case deliberately collides every external identifier in
the two synthetic queries. Even the operation number matches. Vary
the pairing on the dispatch, the reply and the durable result separately
and together. Check a different query, missing access and late delivery
from a retired pairing. Only the current result can settle the entry,
exactly once. This stresses local response handling. Never manufacture
a colliding operation key in a real journal.

## Test module

Save the following as `tests/save/recovery_cases.rs`. Run the
[four offline checks](../0.1.0-draft.2/authorisation-trial.md#reproduction)
from the temporary package root. Include the [Collection cases](collection-cases.md#test-module).
Require six base tests and 21 save tests, including four under
`outcome::queue::recovery::cases` and two under
`outcome::queue::recovery::collection_cases`.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Paired migration cases for desktop and headless.

use super::super::{self as queue, APPROVAL, Admission, HEADLESS, OWNER, Query, Queue, Receipt};
use super::{Dispatch, End, Evidence, Linked, Pairing, Profile, Retained, Session, Snapshot};
use crate::{
    Action, Binding, Change, FIRST, Grant, Installation, Instance, Inventory, Operation, Record,
    Revision, Save, User,
};

const ENDS: [End; 5] = [
    End::Upgrade,
    End::LostKey,
    End::Disconnect,
    End::Restore,
    End::Move,
];
const CURRENT: Revision = Revision(21);
const COMMIT: Revision = Revision(22);
const REUSED: Operation = FIRST.operation;

fn scenario(binding: Binding, reason: End) -> Result<(Retained, Snapshot), &'static str> {
    let previous = Session {
        pairing: Pairing(1),
        profile: if matches!(reason, End::Upgrade) {
            Profile::Bearer
        } else {
            Profile::Bound
        },
        binding,
        generation: FIRST.generation,
    };
    let saved = Change { binding, ..FIRST };
    let mut queue = Queue::default();
    assert_eq!(queue.admit(queue::approved(saved)?), Admission::Added);
    let mut linked = Linked {
        current: previous,
        saved: Vec::new(),
        queue,
    };
    linked.remember(saved.record, saved.bytes);
    let mut source = Session {
        profile: Profile::Bound,
        pairing: Pairing(2),
        ..previous
    };
    if !matches!(reason, End::LostKey) {
        source.binding.grant = Grant(28);
    }
    match reason {
        End::Restore => source.generation = queue::RESTORED,
        End::Move => source.binding.installation = Installation(19),
        End::Upgrade | End::Disconnect | End::LostKey => {}
    }
    let snapshot = Snapshot {
        source,
        record: FIRST.record,
        revision: CURRENT,
        remote: b"another value",
    };
    Ok((linked.end(reason), snapshot))
}

#[test]
fn fresh_pairing_cannot_carry_an_old_approval() -> Result<(), &'static str> {
    for owner in [OWNER, HEADLESS] {
        for reason in ENDS {
            let (retained, snapshot) = scenario(owner, reason)?;
            let Ok(mut linked) = retained.reconnect(snapshot.source) else {
                return Err("valid pairing rejected");
            };
            assert_eq!(linked.queue.0.len(), 0);
            let other = Change {
                bytes: b"another edit",
                ..FIRST
            };
            for actions in [
                &[][..],
                &[Action::Mark],
                &[Action::Approve],
                &[Action::Edit(other), Action::Mark, Action::Approve],
            ] {
                assert!(
                    linked
                        .compare(FIRST.record, snapshot)
                        .ok_or("review")?
                        .save(Some(snapshot), REUSED, actions, Save::Collection)
                        .is_none()
                );
            }
            for mode in [Save::Failed, Save::Autosave, Save::ProjectOnly] {
                assert!(
                    linked
                        .compare(FIRST.record, snapshot)
                        .ok_or("review")?
                        .save(Some(snapshot), REUSED, APPROVAL, mode)
                        .is_none()
                );
            }
            for mode in [Save::Collection, Save::ProjectWithCollection] {
                let fresh = Operation(27);
                let (saved, snapshot) = scenario(owner, reason)?;
                let Ok(mut linked) = saved.reconnect(snapshot.source) else {
                    return Err("valid pairing rejected");
                };
                let result = linked
                    .compare(FIRST.record, snapshot)
                    .ok_or("review")?
                    .save(Some(snapshot), fresh, APPROVAL, mode)
                    .ok_or("missing edit")?;
                assert_eq!(result, Admission::Added);
                let expected = Change {
                    binding: snapshot.source.binding,
                    generation: snapshot.source.generation,
                    operation: fresh,
                    base: CURRENT,
                    ..FIRST
                };
                assert_eq!(linked.current, snapshot.source);
                assert_eq!(
                    linked.saved,
                    [super::Local {
                        record: expected.record,
                        value: expected.bytes
                    }]
                );
                assert_eq!(linked.queue.0, [queue::approved(expected)?]);
            }
        }
    }
    Ok(())
}

#[test]
fn only_the_current_identity_can_reconsider_a_saved_value() -> Result<(), &'static str> {
    for owner in [OWNER, HEADLESS] {
        for reason in ENDS {
            let (mut retained, snapshot) = scenario(owner, reason)?;
            let session = snapshot.source;
            let binding = session.binding;
            let alternatives = [
                Binding {
                    instance: Instance(9),
                    ..binding
                },
                Binding {
                    inventory: Inventory(9),
                    ..binding
                },
                Binding {
                    user: User(9),
                    ..binding
                },
            ];
            let neighbours = alternatives.map(|binding| Session { binding, ..session });
            for wrong in neighbours.into_iter().chain([
                Session {
                    pairing: retained.previous.pairing,
                    ..session
                },
                Session {
                    profile: Profile::Bearer,
                    ..session
                },
            ]) {
                retained = retained
                    .reconnect(wrong)
                    .err()
                    .ok_or("foreign pairing accepted")?;
            }
            let unchanged = Session {
                pairing: session.pairing,
                profile: Profile::Bound,
                ..retained.previous
            };
            let result = retained.reconnect(unchanged);
            assert_eq!(result.is_err(), matches!(reason, End::Restore | End::Move));
        }
    }
    Ok(())
}

#[test]
fn stale_snapshots_or_lost_rights_cancel_the_review() -> Result<(), &'static str> {
    for owner in [OWNER, HEADLESS] {
        let (retained, snapshot) = scenario(owner, End::Disconnect)?;
        let previous = retained.previous;
        let Ok(mut linked) = retained.reconnect(snapshot.source) else {
            return Err("valid pairing rejected");
        };
        for changed in [
            Snapshot {
                source: previous,
                ..snapshot
            },
            Snapshot {
                record: Record(18),
                ..snapshot
            },
            Snapshot {
                remote: FIRST.bytes,
                ..snapshot
            },
        ] {
            assert!(linked.compare(FIRST.record, changed).is_none());
        }
        let updated = Snapshot {
            revision: Revision(23),
            ..snapshot
        };
        for now in [
            None,
            Some(updated),
            Some(Snapshot {
                remote: b"changed",
                ..snapshot
            }),
            Some(Snapshot {
                source: previous,
                ..snapshot
            }),
        ] {
            let review = linked.compare(FIRST.record, snapshot).ok_or("no review")?;
            assert!(
                review
                    .save(now, REUSED, APPROVAL, Save::Collection)
                    .is_none()
            );
        }
    }
    Ok(())
}

#[test]
fn old_receipt_cannot_confirm_a_replacement_queue() -> Result<(), &'static str> {
    for owner in [OWNER, HEADLESS] {
        let (retained, snapshot) = scenario(owner, End::LostKey)?;
        let active = Some(snapshot.source);
        let previous = retained.previous;
        let stale = previous.pairing;
        let Ok(mut linked) = retained.reconnect(snapshot.source) else {
            return Err("valid pairing rejected");
        };
        let result = linked
            .compare(FIRST.record, snapshot)
            .and_then(|review| review.save(Some(snapshot), REUSED, APPROVAL, Save::Collection));
        assert_eq!(result, Some(Admission::Added));
        let query = Query::from(&queue::approved(Change {
            binding: owner,
            ..FIRST
        })?);
        let pairing = snapshot.source.pairing;
        let sent = Dispatch { pairing, query };
        let now = Evidence {
            pairing,
            receipt: Receipt {
                source: query,
                revision: COMMIT,
            },
        };
        let old = Evidence {
            pairing: stale,
            ..now
        };
        let other = Query {
            operation: Operation(29),
            ..query
        };
        let past = Dispatch {
            pairing: stale,
            ..sent
        };
        let different = Dispatch {
            query: other,
            ..sent
        };
        for (access, dispatch, reply, recorded) in [
            (None, sent, now, now),
            (Some(previous), sent, now, now),
            (active, past, now, now),
            (active, different, now, now),
            (active, sent, old, now),
            (active, sent, now, old),
            (active, past, old, old),
        ] {
            assert_eq!(linked.settle(access, dispatch, reply, recorded), None);
            assert_eq!(linked.queue.0.len(), 1);
        }
        assert_eq!(linked.settle(active, sent, now, now), Some(COMMIT));
        assert_eq!(linked.settle(active, sent, now, now), None);
    }
    Ok(())
}
```

## Results

On 23 December 2026 on Windows x86-64 the single-queue example alone
accepted revision 9 from an earlier queue when all query fields and
the recorded result matched. It cannot distinguish pairing lifetimes.
The [local pairing check](recovery-checks.md#local-decisions) rejected
the late reply. The fresh result settled once.

All four additional tests passed. Twenty separate changes failed the
tests. They weakened the pairing, profile, identity, restore, move,
snapshot, approval, save or settlement checks. The intact copy passed
again. Compare with [Depot's service check](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/0d8bb218c135b7ab18a9e7214d5d6f9614a29337f6ba8ebad2f05830145db89d/docs/i0-trust.md#fresh-pairing-across-contract-versions)
for unbound issues after fresh pairing. The two examples cover different
decisions. Neither exercises a live exchange.
