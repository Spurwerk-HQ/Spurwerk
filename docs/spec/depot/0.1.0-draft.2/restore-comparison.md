# Warranty review after a restore and a lost edit reply

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

Apply the [recovery rules](README.md#saving-delivery-and-recovery) to the
[private vehicle](examples/read-private.json) on desktop and headless.
The pending edit is a description change. Its outcome cannot settle a
warranty change. Warranty data is read-only in Spurwerk.

Run the [joint comparison](comparison-suite.md) with the
[Depot observation](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/45e9053136434e9896247518c80d0bd218f4a5ccc900a013c07838276b0cc793/crates/inventory-policy/tests/outcome/restored.rs).
The runner checks the 486 ASCII bytes before writing `restored.bin`.
Each stage reads its own part of the same synthetic sample. The markers,
numbers and grants are local to the trials. No new fields cross D7.

## Interrupted edit

In the [outcome model](outcome-comparison.md) allow an ordinary retry
and a matching receipt before a restore. Then change generation 6 to 7.
Check a due retry, a query before lookup and a query interrupted after
dispatch. The original binding isolates the generation check. Require
reconciliation three times (`RRR`). Repeat with a new grant. Stop the
old request in all three cases (`DDD`). Even a receipt matching the
original request cannot confirm the edit in the restored Collection.
The six decisions are the prefix of the sample.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A restore during delivery or receipt lookup cannot authorise the saved edit.

use std::time::Duration;

use super::super::{Action, Change, Delivery, Failure, Save};
use super::{
    Binding, COMMITTED, Decision, FIRST, Grant, HEADLESS, OWNER, Query, RESTORED, Receipt, granted,
};

const SAMPLE: &[u8; 486] = include_bytes!("../../restored.bin");

#[test]
fn old_edit_stops_before_and_during_receipt_lookup() -> Result<(), &'static str> {
    let due = Failure::Temporary {
        earliest: Duration::ZERO,
    };
    for binding in [OWNER, HEADLESS] {
        let edit = Change { binding, ..FIRST };
        let pending = super::super::save(edit, &[Action::Mark, Action::Approve], Save::Collection)
            .ok_or("missing approved edit")?;
        let query = Query::from(&pending);
        let receipt = Receipt {
            source: query,
            revision: COMMITTED,
        };
        let old = granted(binding, edit.generation);
        assert_eq!(
            pending.retry(Some(binding), edit.generation, due, 0, Duration::ZERO),
            Delivery::Send(edit)
        );
        assert_eq!(
            query.review(old, || (old, Some(receipt))),
            Decision::Review(COMMITTED)
        );

        let fresh = Binding {
            grant: Grant(16),
            ..binding
        };
        let mut observed = Vec::new();
        for current in [binding, fresh] {
            let restored = granted(current, RESTORED);
            observed.push(
                match pending.retry(Some(current), RESTORED, due, 0, Duration::ZERO) {
                    Delivery::Reconcile => b'R',
                    Delivery::Stop => b'D',
                    Delivery::Send(_) | Delivery::Wait => return Err("old edit still eligible"),
                },
            );
            let mut looked_up = false;
            let before = query.review(restored, || {
                looked_up = true;
                (old, Some(receipt))
            });
            assert!(!looked_up);
            let during = query.review(old, || (restored, Some(receipt)));
            for result in [before, during] {
                observed.push(match result {
                    Decision::Reconcile => b'R',
                    Decision::Stop => b'D',
                    Decision::Review(_) => return Err("old receipt reached review"),
                });
            }
        }
        assert_eq!(observed, b"RRRDDD");
        assert_eq!(
            observed.as_slice(),
            SAMPLE.first_chunk::<6>().ok_or("missing decisions")?
        );
    }
    Ok(())
}
```

## New warranty offer

Apply the [private import model](private-comparison.md) after fresh pairing.
Try member masks 0 through 3 in order and vary the installation mask
over the same range for each. Bit 0 permits the provider and bit 1 the
end date. For each pair try no end, 1 January 2028 and 1 January 2029.
Each slot has ten bytes. Use ten hyphens for no offer in this test only.
An offered date requires both bits on both sides, so the first 46 slots
are empty. Compare the last two against the saved and changed dates.

Discard the old preview and credential on revocation. A late reply from
the previous pairing must leave the new preview unchanged, even if the
reply offers a different date. Require deliberate adoption and a successful
Collection save to replace the saved value. Preview, retaining the existing
value, failed saves, Project-only saves and autosave all preserve it.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A warranty offer after restore belongs to the new grant and needs local review.

use super::{Binding, Choice, End, Grant, HEADLESS, LocalField, OWNER, Save, Value};

const SAMPLE: &[u8; 486] = include_bytes!("../../restored.bin");
const SAVED: &[u8; 10] = b"2028-01-01";
const CHANGED: &[u8; 10] = b"2029-01-01";
const OMITTED: &[u8; 10] = b"----------";

fn check_import(previous: Binding, offer: Option<Value>) {
    let saved = Some(Value::Saved);
    let mut old = LocalField::open(previous, saved);
    old.show(previous, Some(Value::Offered));
    old.end(previous, End::Revoked);
    assert_eq!(old.preview, None);
    assert_eq!(old.credential, None);
    assert_eq!(old.collection, saved);

    let fresh = Binding {
        grant: Grant(16),
        ..previous
    };
    let mut current = LocalField::open(fresh, old.collection);
    current.show(fresh, offer);
    let late = match offer {
        Some(Value::Offered) => Value::Saved,
        Some(Value::Saved) | None => Value::Offered,
    };
    current.show(previous, Some(late));
    assert_eq!(current.preview, offer);
    current.decide(Choice::Preview, Save::Collection);
    assert_eq!(current.collection, saved);
    current.decide(Choice::KeepLocal, Save::Collection);
    assert_eq!(current.collection, saved);
    for mode in [Save::Autosave, Save::ProjectOnly, Save::Failed] {
        current.decide(Choice::Adopt, mode);
        assert_eq!(current.collection, saved);
    }
    for mode in [Save::Collection, Save::ProjectWithCollection] {
        let mut reviewed = current;
        reviewed.decide(Choice::Adopt, mode);
        assert_eq!(reviewed.collection, offer.or(saved));
    }
}

#[test]
fn only_a_fresh_visible_date_can_replace_the_saved_end() -> Result<(), &'static str> {
    let (_, values) = SAMPLE.split_first_chunk::<6>().ok_or("missing decisions")?;
    let (slots, remainder) = values.as_chunks::<10>();
    assert_eq!(remainder, &[]);
    let mut dates = slots.iter();
    for member in 0..4 {
        for installation in 0..4 {
            for source in [OMITTED, SAVED, CHANGED] {
                let actual = dates.next().ok_or("missing warranty date slot")?;
                let expected = if member & installation == 3 {
                    source
                } else {
                    OMITTED
                };
                assert_eq!(actual, expected);
                let offer = if actual == OMITTED {
                    None
                } else if actual == SAVED {
                    Some(Value::Saved)
                } else {
                    Some(Value::Offered)
                };
                for previous in [OWNER, HEADLESS] {
                    check_import(previous, offer);
                }
            }
        }
    }
    assert!(dates.next().is_none());
    Ok(())
}
```

These models check the decisions after decoding. Persistent state, actual
restore and client interaction remain separate [delivery checks](delivery-checks.md).
