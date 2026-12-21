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

Review the decoded item in one pairing's journal under current rights.
An absent item operation ID identifies an incoming change. It never
acknowledges local work, even at the expected revision. Do not copy a
movement ID into the item. For a present ID compare the generation, target
and revision with the original receipt. Reconcile if any evidence is missing
or differs. See [operation visibility](fields.md#operation-visibility).

Seven tests passed on Windows x86-64. A temporary variant that treated a
foreign change as confirmation failed. Five other temporary changes failed.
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

use std::io::{self, Write as _};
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

    fn receipt(&self, operation: Operation) -> Option<&Commit> {
        self.commits.iter().find(|entry| {
            entry.request.generation == self.generation && entry.request.operation == operation
        })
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
        if let Some(entry) = self.receipt(request.operation) {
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

const CHANGES: [Request; 4] = [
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
];

#[test]
fn changing_any_part_of_the_committed_request_is_key_reuse() {
    let mut state = Journal::new();
    assert_eq!(
        state.attempt(EDIT, Granted, Duration::ZERO),
        Applied(Revision(2))
    );
    for changed in CHANGES {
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

fn replay_marker(
    access: Permission,
    generation: Generation,
    retry: Request,
    age: Duration,
) -> char {
    let mut journal = Journal::new();
    let original = Revision(2);
    assert_eq!(
        journal.attempt(EDIT, Granted, Duration::ZERO),
        Applied(original)
    );
    journal.generation = generation;
    let outcome = journal.attempt(retry, access, age);
    assert_eq!(journal.commits.len(), 1);
    let lookup = matches!(access, Granted) && generation == EDIT.generation;
    assert_eq!(journal.lookups, 1 + usize::from(lookup));
    match outcome {
        Replayed(revision) => {
            assert_eq!(revision, original);
            'C'
        }
        ChangedRequest => 'K',
        Reconcile => 'R',
        Denied => 'D',
        Applied(_) | Stale => 'X',
    }
}

#[test]
fn committed_edit_matrix() -> io::Result<()> {
    let limit = Duration::from_hours(24);
    let elapsed = [
        Duration::ZERO,
        Duration::from_secs(60),
        limit.saturating_sub(Duration::from_nanos(1)),
        limit,
        limit + Duration::from_hours(1),
    ];
    let mut decisions = String::new();
    for permission in [Granted, Revoked] {
        for current in [EDIT.generation, Generation(2)] {
            for retry in std::iter::once(EDIT).chain(CHANGES) {
                for age in elapsed {
                    let marker = replay_marker(permission, current, retry, age);
                    let expected = match permission {
                        Revoked => 'D',
                        Granted if current != EDIT.generation => 'R',
                        Granted if retry != EDIT => 'K',
                        Granted if age >= limit => 'R',
                        Granted => 'C',
                    };
                    assert_eq!(marker, expected, "case {}", decisions.len() + 1);
                    decisions.push(marker);
                }
            }
        }
    }
    assert_eq!(decisions.len(), 100);
    writeln!(io::stdout().lock(), "replay-v1 {decisions}")
}

#[derive(Clone, Copy)]
struct Change {
    generation: Generation,
    target: &'static str,
    revision: Revision,
    operation: Option<Operation>,
}

#[derive(Debug, Eq, PartialEq)]
enum Review {
    Confirmed,
    Incoming,
    Denied,
    Reconcile,
}

impl Journal {
    fn review(&self, item: Change, access: Permission) -> Review {
        if matches!(access, Revoked) {
            return Review::Denied;
        }
        if item.generation != self.generation {
            return Review::Reconcile;
        }
        let Some(operation) = item.operation else {
            return Review::Incoming;
        };
        if self.receipt(operation).is_some_and(|entry| {
            entry.request.target == item.target && entry.revision == item.revision
        }) {
            Review::Confirmed
        } else {
            Review::Reconcile
        }
    }
}

#[test]
fn a_change_confirms_only_its_matching_receipt() {
    let own = Change {
        generation: EDIT.generation,
        target: EDIT.target,
        revision: Revision(2),
        operation: Some(EDIT.operation),
    };
    let mut journal = Journal::new();
    assert_eq!(journal.review(own, Granted), Review::Reconcile);
    assert_eq!(
        journal.attempt(EDIT, Granted, Duration::ZERO),
        Applied(own.revision)
    );
    assert_eq!(journal.review(own, Granted), Review::Confirmed);
    assert_eq!(journal.review(own, Revoked), Review::Denied);
    for changed in [
        Change {
            generation: Generation(2),
            ..own
        },
        Change {
            revision: Revision(3),
            ..own
        },
        Change {
            target: "records/vehicle-18",
            ..own
        },
        Change {
            operation: Some(Operation(2)),
            ..own
        },
    ] {
        assert_eq!(journal.review(changed, Granted), Review::Reconcile);
    }
    assert_eq!(journal.current(), own.revision);
}

#[test]
fn a_foreign_change_cannot_confirm_a_local_edit_at_the_same_revision() {
    let mut journal = Journal::new();
    assert_eq!(
        journal.attempt(EDIT, Granted, Duration::ZERO),
        Applied(Revision(2))
    );
    let item = Change {
        generation: EDIT.generation,
        target: EDIT.target,
        revision: journal.current(),
        operation: None,
    };
    assert_eq!(journal.review(item, Granted), Review::Incoming);
    assert_eq!(journal.review(item, Revoked), Review::Denied);
    assert_eq!(journal.commits.len(), 1);
}
```

## Comparing both replay decisions

Use PowerShell 7.7.1 with the isolated package above and a separate trusted
Depot checkout containing the [ordered replay test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1).
Use reviewed local sources and a prepared Cargo cache. Set three absolute
paths in the session. `$trial` is the scratch package, `$depot` is the Depot
root and `$outputRoot` is a fresh temporary directory outside both projects.
The commands use different build directories. Neither project loads the
other's code. Record both Git revisions alongside the results.

Compare each position in order. The outer loop covers granted then revoked
access. For each, use the original then a restored generation. Within each
generation retry the same edit, then change just the operation kind, record,
base or bytes. The five ages for each request are zero, one minute, one
nanosecond before 24 hours, 24 hours and 25 hours. Each case starts with a
committed edit. A matching receipt is **C**, a different request under the
same key **K**, reconciliation **R** and denial **D**. Check the original
receipt and lookup count inside each test before reporting its decisions.

```powershell
$ErrorActionPreference = 'Stop'
if (!$trial -or !$depot -or !$outputRoot) { throw 'Set all three paths' }
function Get-ReplayTrace([string]$Directory, [string]$Test, [string[]]$PackageArgs) {
    Push-Location -LiteralPath $Directory
    try {
        $target = Join-Path $outputRoot $Test
        $log = cargo +1.100.1 test --locked --offline --target-dir $target @PackageArgs `
            --test $Test -- committed_edit_matrix --exact --quiet
        if ($LASTEXITCODE) { throw "Cargo failed for $Test" }
        $rows = @($log | Where-Object { $_ -clike 'replay-v1 *' })
        if ($rows.Count -ne 1 -or $rows[0] -cnotmatch '^replay-v1 [CDKR]{100}$') {
            throw "Missing or malformed result for $Test"
        }
        $passed = @($log | Where-Object { $_ -cmatch '^test result: ok\. 1 passed; 0 failed; 0 ignored;' })
        if ($passed.Count -ne 1) {
            throw "Expected one executed test for $Test"
        }
        return $rows[0].Substring('replay-v1 '.Length)
    } finally {
        Pop-Location
    }
}

$expected = 'CCCRR' + ('K' * 20) + ('R' * 25) + ('D' * 50)
$client = Get-ReplayTrace $trial 'delivery' @()
$service = Get-ReplayTrace $depot 'replay' @('-p', 'spwk-depot-inventory-policy')
for ($index = 0; $index -lt $expected.Length; $index++) {
    if ($client[$index] -cne $expected[$index] -or $service[$index] -cne $expected[$index]) {
        throw "Unexpected replay decision at position $($index + 1)"
    }
}
'Both traces passed 100 ordered replay cases.'
```

On 21 December 2026 both trials matched all 100 positions. This checks
synthetic decisions only. Run the joint product scenarios separately.
