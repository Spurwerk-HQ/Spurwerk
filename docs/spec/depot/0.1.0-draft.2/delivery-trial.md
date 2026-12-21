# Independent Rust trial for replay decisions

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Reference cases](delivery-checks.md) · [Conformance](checks.md)

Exercise a single synthetic record, instance, inventory and actor. The
[reference trace](delivery-checks.md#a-lost-reply) creates a lot. This
trial uses an edit so a second commit can change the base revision. It
compares inert byte markers after request validation. Each test starts
with fresh state. A journal entry represents one complete commit.

Check permission and generation before lookup. For a known operation
compare all request parts before returning the original receipt. Another
edit must not change that receipt. The replay window runs from commit,
excluding the instant 24 hours later. In this trial a clock observation
before commit also requires reconciliation. A new generation can use
its own independent operation namespace only after reconciliation and
fresh approval. The test supplies those decisions as inputs.

Four tests passed on Windows x86-64. Five temporary changes failed.
They admitted the exact deadline, returned the latest revision, reversed
the generation comparison, inverted the permission check or ignored a
changed request. The trial does not run either product, authenticate a
grant, test concurrent storage or verify the audit and event transaction.

## Reproduction

On 21 December 2026 @greluc extended the Rust 1.100.1 exception to this
isolated trial. O-76 and the main workspace remain unchanged. Prepare the
[dependency-free scratch package](authorisation-trial.md#reproduction).
Save the following block as `tests/delivery.rs` in that directory. Run the
format, test, Clippy and documentation commands there. Stop on any error.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In-memory delivery decisions for one synthetic instance, inventory and actor.

#![cfg(test)]

use std::time::Duration;

use Decision::{Applied, ChangedRequest, Denied, Reconcile, Replayed, Stale};
use Permission::{Granted, Revoked};

#[derive(Clone, Copy, Eq, PartialEq)]
struct Operation(u8);

#[derive(Clone, Copy, Eq, PartialEq)]
struct Generation(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Revision(usize);

#[derive(Clone, Copy, Eq, PartialEq)]
enum Method {
    Patch,
    Post,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Request {
    generation: Generation,
    operation: Operation,
    method: Method,
    target: &'static str,
    base: Revision,
    body: &'static [u8],
}

#[derive(Clone, Copy)]
enum Permission {
    Granted,
    Revoked,
}

#[derive(Debug, Eq, PartialEq)]
enum Decision {
    Applied(Revision),
    Replayed(Revision),
    ChangedRequest,
    Stale,
    Reconcile,
    Denied,
}

struct Commit {
    request: Request,
    revision: Revision,
    at: Duration,
}

struct Journal {
    generation: Generation,
    commits: Vec<Commit>,
    lookups: usize,
}

impl Journal {
    fn new() -> Self {
        Self {
            generation: EDIT.generation,
            commits: Vec::new(),
            lookups: 0,
        }
    }

    fn current(&self) -> Revision {
        self.commits
            .last()
            .map_or(EDIT.base, |entry| entry.revision)
    }

    fn attempt(&mut self, request: Request, permission: Permission, now: Duration) -> Decision {
        const WINDOW: Duration = Duration::from_hours(24);
        if matches!(permission, Revoked) {
            return Denied;
        }
        if request.generation != self.generation {
            return Reconcile;
        }
        self.lookups += 1;
        if let Some(entry) = self.commits.iter().find(|entry| {
            entry.request.generation == self.generation
                && entry.request.operation == request.operation
        }) {
            if entry.request != request {
                return ChangedRequest;
            }
            return match now.checked_sub(entry.at) {
                Some(age) if age < WINDOW => Replayed(entry.revision),
                _ => Reconcile,
            };
        }
        if request.base != self.current() {
            return Stale;
        }
        let revision = Revision(self.current().0 + 1);
        self.commits.push(Commit {
            request,
            revision,
            at: now,
        });
        Applied(revision)
    }
}

const EDIT: Request = Request {
    generation: Generation(1),
    operation: Operation(1),
    method: Method::Patch,
    target: "records/vehicle-17",
    base: Revision(1),
    body: b"edit",
};

#[test]
fn retry_returns_the_original_receipt_after_another_edit() {
    let mut state = Journal::new();
    assert_eq!(
        state.attempt(EDIT, Granted, Duration::ZERO),
        Applied(Revision(2))
    );
    let second = Request {
        operation: Operation(2),
        base: Revision(2),
        ..EDIT
    };
    assert_eq!(
        state.attempt(second, Granted, Duration::ZERO),
        Applied(Revision(3))
    );
    assert_eq!(
        state.attempt(EDIT, Granted, Duration::from_secs(60)),
        Replayed(Revision(2))
    );
    let outdated = Request {
        operation: Operation(3),
        ..EDIT
    };
    assert_eq!(state.attempt(outdated, Granted, Duration::ZERO), Stale);
    assert_eq!(state.current(), Revision(3));
    assert_eq!(state.commits.len(), 2);
}

#[test]
fn changing_any_part_of_the_committed_request_is_key_reuse() {
    let mut state = Journal::new();
    assert_eq!(
        state.attempt(EDIT, Granted, Duration::ZERO),
        Applied(Revision(2))
    );
    for changed in [
        Request {
            method: Method::Post,
            ..EDIT
        },
        Request {
            target: "records/vehicle-18",
            ..EDIT
        },
        Request {
            base: Revision(2),
            ..EDIT
        },
        Request {
            body: b"edit ",
            ..EDIT
        },
    ] {
        assert_eq!(
            state.attempt(changed, Granted, Duration::ZERO),
            ChangedRequest
        );
    }
    assert_eq!(state.commits.len(), 1);
}

#[test]
fn replay_does_not_extend_the_window_or_erase_the_original_outcome() {
    let mut state = Journal::new();
    let issued = Duration::from_secs(61);
    let deadline = issued + Duration::from_hours(24);
    assert_eq!(state.attempt(EDIT, Granted, issued), Applied(Revision(2)));
    assert_eq!(state.attempt(EDIT, Granted, Duration::ZERO), Reconcile);
    assert_eq!(
        state.attempt(
            EDIT,
            Granted,
            deadline.saturating_sub(Duration::from_nanos(1))
        ),
        Replayed(Revision(2))
    );
    assert_eq!(state.attempt(EDIT, Granted, deadline), Reconcile);
    assert_eq!(
        state.attempt(EDIT, Granted, deadline + Duration::from_secs(1)),
        Reconcile
    );
    assert_eq!(state.commits.len(), 1);
}

#[test]
fn denial_and_restore_precede_any_receipt_lookup() {
    let mut state = Journal::new();
    assert_eq!(state.attempt(EDIT, Revoked, Duration::ZERO), Denied);
    assert_eq!(state.lookups, 0);
    assert_eq!(
        state.attempt(EDIT, Granted, Duration::ZERO),
        Applied(Revision(2))
    );
    assert_eq!(state.attempt(EDIT, Revoked, Duration::ZERO), Denied);
    state.generation = Generation(2);
    assert_eq!(state.attempt(EDIT, Revoked, Duration::ZERO), Denied);
    assert_eq!(state.attempt(EDIT, Granted, Duration::ZERO), Reconcile);
    assert_eq!(state.lookups, 1);
    let fresh = Request {
        generation: Generation(2),
        base: Revision(2),
        ..EDIT
    };
    assert_eq!(
        state.attempt(fresh, Granted, Duration::ZERO),
        Applied(Revision(3))
    );
    assert_eq!(state.commits.len(), 2);
}
```
