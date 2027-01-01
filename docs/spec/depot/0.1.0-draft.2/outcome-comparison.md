# Comparing original results after an uncertain submission

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

## Read-only recovery

After the third retry or at 24 hours, the [saved edit](save-trial.md)
requires reconciliation. Use the original operation and generation for
the [outcome request](openapi.json). The local query retains the expected
record and the binding to the originating pairing. Neither the local
binding nor the edit body is an extra request parameter. On a generation
change, stop the old request and require pairing and a fresh snapshot
under the [recovery rules](README.md#saving-delivery-and-recovery).

Compare the [Depot cases](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/c28e8c813109f17deba22e8bdd19bf8f43e48908152072c9217d51164e8c1e62/crates/inventory-policy/tests/outcome.rs)
with the desktop and headless models independently. For each of five
initial access states, vary access again before disclosing the result.
Try current rights, loss of membership rights, loss of installation
rights, a different grant and a restored generation in that order.
For each pair try a match, no result and substituted grant, generation
and operation. A refusal before lookup skips the read entirely.

- `C` makes the committed revision available for comparison with the
  fresh snapshot. It cannot confirm a later revision or issue a write.
- `D` stops disclosure on loss of rights or mismatched evidence.
- `R` requires reconciliation after restore or an absent result.

A substituted journal key is a service-side refusal. The client model
also checks the local dispatch context before using a decoded receipt.
The markers describe decisions in the trial. They are never sent on
the wire.

## Reproduction

Prepare [the saved edit](save-trial.md#reproduction) in the temporary
Rust 1.100.1 package. After [running both comparisons](comparison-checks.md#run-both-comparisons)
run this block once in the same PowerShell 7.7.1 session. Keep all
outputs outside the repositories. The helper requires one successful
test and a byte-for-byte match before creating the sample.

```powershell
$expected = 'CRDDD' + ('D' * 15) + ('R' * 5) + ('D' * 75) + ('R' * 25)
$sample = Get-DepotTrace $depot outcome outcome_matrix 'outcome-v1 ' @(
    '-p', 'spwk-depot-inventory-policy'
)
Write-DepotSample 'outcomes.bin' $sample $expected
```

Save the Rust block below as `tests/save/outcome.rs` in the scratch
package. Append a blank line and these lines to `tests/save.rs`.

```rust,ignore
#[path = "save/outcome.rs"]
mod outcome;
```

Repeat the [Cargo checks](authorisation-trial.md#reproduction) from the
package root. The three tests also exercise a different installation
and a different record under the same operation number.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local review of receipts for saved edits after an uncertain submission.

use std::time::Duration;

use super::{
    Action, Binding, Change, Delivery, FIRST, Failure, Generation, Grant, Installation, OWNER,
    Operation, Pending, Record, Revision, Save,
};

const HEADLESS: Binding = Binding {
    installation: Installation(14),
    grant: Grant(15),
    ..OWNER
};
const RESTORED: Generation = Generation(7);
const COMMITTED: Revision = Revision(9);
const SAMPLE: &[u8; 125] = include_bytes!("../../outcomes.bin");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Query {
    binding: Binding,
    generation: Generation,
    operation: Operation,
    record: Record,
}

#[derive(Clone, Copy)]
enum Access {
    Granted {
        binding: Binding,
        generation: Generation,
    },
    MemberLost,
    InstallationLost,
}

#[derive(Clone, Copy)]
struct Receipt {
    source: Query,
    revision: Revision,
}

#[derive(Debug, Eq, PartialEq)]
enum Decision {
    Review(Revision),
    Reconcile,
    Stop,
}

impl From<&Pending> for Query {
    fn from(pending: &Pending) -> Self {
        let change = pending.0;
        Self {
            binding: change.binding,
            generation: change.generation,
            operation: change.operation,
            record: change.record,
        }
    }
}

impl Query {
    fn review(self, before: Access, read: impl FnOnce() -> (Access, Option<Receipt>)) -> Decision {
        if let Some(reason) = self.refusal(before) {
            return reason;
        }
        let (after, reply) = read();
        if let Some(reason) = self.refusal(after) {
            return reason;
        }
        match reply {
            Some(receipt) if receipt.source == self => Decision::Review(receipt.revision),
            Some(_) => Decision::Stop,
            None => Decision::Reconcile,
        }
    }

    fn refusal(self, access: Access) -> Option<Decision> {
        let Access::Granted {
            binding,
            generation,
        } = access
        else {
            return Some(Decision::Stop);
        };
        if self.binding != binding {
            Some(Decision::Stop)
        } else if self.generation != generation {
            Some(Decision::Reconcile)
        } else {
            None
        }
    }
}

fn granted(binding: Binding, generation: Generation) -> Access {
    Access::Granted {
        binding,
        generation,
    }
}

fn request(binding: Binding) -> Result<Query, &'static str> {
    let entry = Change { binding, ..FIRST };
    let pending = super::save(entry, &[Action::Mark, Action::Approve], Save::Collection)
        .ok_or("missing saved change")?;
    let failure = Failure::Temporary {
        earliest: Duration::ZERO,
    };
    for (count, elapsed) in [(0, Duration::from_hours(24)), (3, Duration::ZERO)] {
        assert_eq!(
            pending.retry(Some(binding), entry.generation, failure, count, elapsed),
            Delivery::Reconcile
        );
    }
    let query = Query::from(&pending);
    assert_eq!(query.binding, binding);
    assert_eq!(query.generation, FIRST.generation);
    assert_eq!(query.record, FIRST.record);
    assert_eq!(query.operation, FIRST.operation);
    Ok(query)
}

#[test]
fn original_outcomes() -> Result<(), &'static str> {
    for binding in [OWNER, HEADLESS] {
        let query = request(binding)?;
        let other = Binding {
            grant: Grant(21),
            ..binding
        };
        let rights = [
            granted(binding, FIRST.generation),
            Access::MemberLost,
            Access::InstallationLost,
            granted(other, FIRST.generation),
            granted(binding, RESTORED),
        ];
        let sources = [
            Some(query),
            None,
            Some(Query {
                binding: other,
                ..query
            }),
            Some(Query {
                generation: RESTORED,
                ..query
            }),
            Some(Query {
                operation: Operation(18),
                ..query
            }),
        ];
        let mut sample = SAMPLE.iter();
        for before in rights {
            for after in rights {
                for source in sources {
                    let result = query.review(before, || {
                        let reply = source.map(|source| Receipt {
                            source,
                            revision: COMMITTED,
                        });
                        (after, reply)
                    });
                    let expected = match sample.next() {
                        Some(b'C') => Decision::Review(COMMITTED),
                        Some(b'D') => Decision::Stop,
                        Some(b'R') => Decision::Reconcile,
                        _ => return Err("missing or unknown outcome"),
                    };
                    assert_eq!(result, expected);
                }
            }
        }
        assert_eq!(sample.next(), None);
    }
    Ok(())
}

#[test]
fn a_foreign_or_restored_query_never_runs() -> Result<(), &'static str> {
    let query = request(OWNER)?;
    let moved = Binding {
        installation: HEADLESS.installation,
        ..OWNER
    };
    for (access, expected) in [
        (granted(HEADLESS, FIRST.generation), Decision::Stop),
        (granted(moved, FIRST.generation), Decision::Stop),
        (Access::MemberLost, Decision::Stop),
        (Access::InstallationLost, Decision::Stop),
        (granted(OWNER, RESTORED), Decision::Reconcile),
    ] {
        let mut read = false;
        let result = query.review(access, || {
            read = true;
            (access, None)
        });
        assert!(!read);
        assert_eq!(result, expected);
        let matching = Receipt {
            source: query,
            revision: COMMITTED,
        };
        let current = granted(OWNER, FIRST.generation);
        assert_eq!(query.review(current, || (access, Some(matching))), expected);
    }
    Ok(())
}

#[test]
fn a_matching_number_cannot_substitute_a_record_or_an_installation() -> Result<(), &'static str> {
    for (owner, other) in [(OWNER, HEADLESS), (HEADLESS, OWNER)] {
        let query = request(owner)?;
        let binding = Binding {
            installation: other.installation,
            ..owner
        };
        let current = granted(owner, FIRST.generation);
        for source in [
            Query {
                record: Record(18),
                ..query
            },
            Query { binding, ..query },
        ] {
            let receipt = Receipt {
                source,
                revision: COMMITTED,
            };
            assert_eq!(
                query.review(current, || (current, Some(receipt))),
                Decision::Stop
            );
        }
    }
    Ok(())
}
```

## Results

On 22 December 2026 on Windows x86-64 each client matched all 125
decisions. Both retry limits led to the same original query. The tests
rejected ten faulty client copies, including skipped revalidation,
partial key comparisons and a substituted revision. With the grant
unchanged, a different installation stopped both dispatch and review. Changing each
sample position, shortening or extending the result produced 127
refusals before file creation.

The trial uses one decoded object edit. Compare [record kinds and a
split lot](checks.md#receipt-target-comparison) and check [revision
tags](wire-check/README.md#record-revisions) separately. Response
parsing, creation and atomic storage in actual clients and a live
connection remain separate [conformance checks](checks.md).
