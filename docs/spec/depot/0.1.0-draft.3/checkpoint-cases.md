# Collection checkpoints and matching receipts

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Interruption test](restart-checks.md#reproduction) ·
[Queue comparison](collection-cases.md#journal-comparison)

## Decisions

The synthetic catalogue contains only five known states per client.
Rebuild the corresponding typed queue only on exact equality with
one complete sample. Preserve the two approved changes, including their
destination, generation, base revision, operation number and original
bytes. Exclude the third record from every queue. A completed receipt
removes only its own entry. An uncertain change keeps its number and
retry count. Supply elapsed time separately to check eligibility at
30 seconds and at the 24-hour limit. These fixtures assume a trusted
age and a temporary failure. They do not measure clock continuity.

Use operation 1 from each client's half of the checked
[Depot journal](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/0d8bb218c135b7ab18a9e7214d5d6f9614a29337f6ba8ebad2f05830145db89d/crates/inventory-policy/tests/outcome.rs).
Require the expected record and committed revision before using the
receipt. Check lost permission and changed generation before retry.
Eligibility alone sends nothing. Compare the receipt, require a recorded
result and reject a second settlement. The service supplied the committed
result in advance. This exercises the client side of a lost reply.
The [PostgreSQL interruption trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/0d8bb218c135b7ab18a9e7214d5d6f9614a29337f6ba8ebad2f05830145db89d/docs/i0-driver-tls.md#lost-commit-reply)
covers the separate database commit boundary.

## Fixture module

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match the approved edits and server receipt after restart.

use std::io;
use std::time::Duration;

use super::super::{
    self as queue, Admission, COMMITTED, HEADLESS, LIMIT, Query, Queue, RESTORED, Receipt,
};
use super::{MAX_SAMPLE, State};
use crate::{Binding, Delivery, FIRST, Failure, Pending};

const TRIPLE_BYTES: usize = 9;
const CLIENT_BYTES: usize = TRIPLE_BYTES * LIMIT as usize;
const JOURNAL: &[u8; CLIENT_BYTES * 2] = include_bytes!("../../journal.bin");
const RETRIES: u8 = 3;

fn approved(owner: Binding, number: u8) -> io::Result<Pending> {
    queue::approved(queue::edit(owner, number)).map_err(io::Error::other)
}

fn receipt(owner: Binding) -> io::Result<Receipt> {
    let source = Query::from(&approved(owner, 1)?);
    let offset = if owner == HEADLESS { CLIENT_BYTES } else { 0 };
    let expected = format!(
        "{:03}{:03}{:03}",
        source.operation.0, source.record.0, COMMITTED.0
    );
    if JOURNAL.get(offset..offset + TRIPLE_BYTES) != Some(expected.as_bytes()) {
        return Err(io::Error::other("journal mismatch"));
    }
    Ok(Receipt {
        source,
        revision: COMMITTED,
    })
}

fn pending(owner: Binding, state: State) -> io::Result<Queue> {
    let mut queue = Queue::default();
    if state != State::Local {
        for number in [1, 2] {
            assert_eq!(queue.admit(approved(owner, number)?), Admission::Added);
        }
    }
    if state == State::Recorded {
        let saved = receipt(owner)?;
        let rights = queue::granted(owner, FIRST.generation);
        assert_eq!(
            queue.settle(saved.source, rights, || (rights, Some(saved)), Some(saved)),
            Some(saved.revision)
        );
    }
    Ok(queue)
}

pub(super) fn image(owner: Binding, state: State) -> io::Result<Vec<u8>> {
    let changes = pending(owner, state)?;
    let records = [1, 2, 3].map(|n| queue::edit(owner, n).record);
    let local = [FIRST.bytes, FIRST.bytes, b"private description"];
    let sent = match state {
        State::Local | State::Approved => None,
        State::Sent | State::Recorded => Some(0),
        State::Exhausted => Some(RETRIES),
    };
    let result = if state == State::Recorded {
        let saved = receipt(owner)?;
        Some((saved.source, saved.revision))
    } else {
        None
    };
    let entries = changes.0;
    let sample = format!("{records:?} {local:?} {entries:?} {sent:?} {result:?}");
    assert!(sample.len() <= MAX_SAMPLE);
    Ok(sample.into_bytes())
}

pub(super) fn recover(owner: Binding, state: State) -> io::Result<()> {
    let mut restored = pending(owner, state)?;
    let first = approved(owner, 1)?;
    let second = approved(owner, 2)?;
    match state {
        State::Local => assert_eq!(restored.0.len(), 0),
        State::Approved => {
            assert_eq!(restored.0, [first, second]);
        }
        State::Recorded => assert_eq!(restored.0, [second]),
        State::Sent | State::Exhausted => {
            let item = restored
                .0
                .first()
                .ok_or_else(|| io::Error::other("missing operation"))?;
            assert_eq!(item, &first);
            let failure = Failure::Temporary {
                earliest: Duration::ZERO,
            };
            let age = Duration::from_secs(30);
            let attempts = if state == State::Sent { 0 } else { RETRIES };
            assert_eq!(
                item.retry(None, FIRST.generation, failure, attempts, age),
                Delivery::Stop
            );
            assert_eq!(
                item.retry(Some(owner), RESTORED, failure, attempts, age),
                Delivery::Reconcile
            );
            assert_eq!(
                item.retry(
                    Some(owner),
                    FIRST.generation,
                    failure,
                    attempts,
                    Duration::from_hours(24)
                ),
                Delivery::Reconcile
            );
            let expected = if state == State::Sent {
                Delivery::Send(first.0)
            } else {
                Delivery::Reconcile
            };
            assert_eq!(
                item.retry(Some(owner), FIRST.generation, failure, attempts, age),
                expected
            );
            let saved = receipt(owner)?;
            let access = queue::granted(owner, FIRST.generation);
            let read = || (access, Some(saved));
            assert_eq!(restored.settle(saved.source, access, read, None), None);
            assert_eq!(restored.0.len(), 2);
            assert_eq!(
                restored.settle(saved.source, access, read, Some(saved)),
                Some(COMMITTED)
            );
            assert_eq!(
                restored.settle(saved.source, access, read, Some(saved)),
                None
            );
            assert_eq!(restored.0, [second]);
        }
    }
    Ok(())
}
```

## Results

On 23 December 2026 on Windows x86-64 all 16 child exits left the expected
save and candidate state. The other installation refused every save.
Empty, partial, extended and oversized samples failed. The complete
package passed 29 tests, formatting, Clippy and rustdoc on Rust 1.100.1.

Seven temporary variants failed. They preferred the candidate, reset
or omitted the retry limit, accepted trailing bytes, sent a private
edit, retired a change before recording the result or selected the
other client's journal entry. The intact copy passed again.
