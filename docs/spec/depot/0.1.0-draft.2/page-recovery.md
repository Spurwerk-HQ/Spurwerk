# Delayed pages after a subscription stops

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Page trial](pages-trial.md) · [Joint comparison](comparison-checks.md#stopped-reads)

## Cases

The [independent page cases](comparison-checks.md#pages) decide one
reply at a time. Here the desktop and headless models each retain the
same dispatch across several replies. An outstanding request belongs
to one subscription. Retiring it leaves the last durable checkpoint
intact. A fresh snapshot uses its own identity.

Exercise page three twice, first in a snapshot and then in changes.
Each row starts with a fresh dispatch. The first four rows end with a
late final page, a continuation, a durably recorded conflict and a
second expiry, all with the original access evidence.

| Initial condition | Expected sequence |
|---|---|
| Expiry | Restart and discard all four late replies (`XRRRR`). |
| Lost member right | Stop and discard all four (`DRRRR`). |
| Lost installation right | Stop and discard all four (`DRRRR`). |
| Restore | Require fresh pairing and discard all four (`GRRRR`). |
| Foreign grant followed by the four initial conditions on a prior dispatch | Deny the foreign caller (`D`), handle the earlier replies (`RDDG`) and allow the current authorised save to reach the original watermark (`B`). |

In the last row the client also checks that a volatile page can still
be saved and that a duplicate expiry after success is discarded. The
52 shared results exclude these client-only assertions. The [Depot test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/165cdd739727fe1c569c779c1fcbfc3cc6e54601f5c9e0f0ea5717a923f42b67/crates/inventory-policy/tests/checkpoint/recovery.rs)
checks member and installation permission separately. Both losses appear
as a withdrawal to the client.

## Reproduction

Follow the [page trial](pages-trial.md#reproduction) under the same isolated
Rust 1.100.1 exception. Save the block below as `tests/pages/recovery.rs`.
In `tests/pages.rs` add `#[path = "pages/recovery.rs"]` and `mod recovery;`
on separate lines after the [notes module](note-comparison.md#reproduction).
Run the [joint procedure](comparison-checks.md#run-both-comparisons)
to create the checked note input, then the four [package checks](authorisation-trial.md#reproduction).
Every input is a synthetic decoded value. The trial uses no transport,
persistent storage or product credentials.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordered responses to a single synthetic page dispatch.

use std::io::{self, Write as _};

use super::{
    ACTIVE, Access, Batch, Dispatch, HERE, Local, MORE, Outcome, PREVIOUS, Read, Reply,
    Subscription, WATERMARK, marker, page,
};

struct Waiting<'a>(Option<&'a Batch<'a>>);

impl Waiting<'_> {
    fn receive(
        &mut self,
        source: Subscription,
        access: Access,
        request: Dispatch,
        reply: Reply,
    ) -> Outcome {
        let Some(batch) = self.0 else {
            return Outcome::Discard;
        };
        if source != batch.active.subscription {
            return Outcome::Stop;
        }
        let decision = batch.review(access, request, reply);
        if request == batch.active {
            match decision {
                Outcome::Restart | Outcome::Stop | Outcome::PairAgain | Outcome::Fetch(_) => {
                    self.0 = None;
                }
                Outcome::Hold | Outcome::Discard | Outcome::Limit => {}
            }
        }
        decision
    }
}

fn sequence(batch: &Batch<'_>, peer: Subscription, trace: &mut String) -> io::Result<()> {
    let dispatch = batch.active;
    let owner = dispatch.subscription;
    let saved = page(None, WATERMARK, Local::Committed);
    // The client sees the same withdrawal for lost member and installation rights.
    let triggers = [
        (Access::Current, Reply::Gone),
        (Access::Withdrawn, saved),
        (Access::Withdrawn, saved),
        (Access::Restored, saved),
    ];
    for (access, trigger) in triggers {
        let mut waiting = Waiting(Some(batch));
        trace.push(marker(waiting.receive(owner, access, dispatch, trigger))?);
        for delayed in [
            saved,
            page(Some(MORE), WATERMARK, Local::Committed),
            page(None, WATERMARK, Local::ConflictSaved),
            Reply::Gone,
        ] {
            trace.push(marker(waiting.receive(
                owner,
                Access::Current,
                dispatch,
                delayed,
            ))?);
        }
    }
    let mut waiting = Waiting(Some(batch));
    trace.push(marker(waiting.receive(
        peer,
        Access::Current,
        dispatch,
        Reply::Gone,
    ))?);
    let earlier = Dispatch {
        serial: 2,
        ..dispatch
    };
    for (access, trigger) in triggers {
        trace.push(marker(waiting.receive(owner, access, earlier, trigger))?);
    }
    let volatile = page(None, WATERMARK, Local::Volatile);
    assert_eq!(
        waiting.receive(owner, Access::Current, dispatch, volatile),
        Outcome::Hold
    );
    let success = waiting.receive(owner, Access::Current, dispatch, saved);
    trace.push(marker(success)?);
    assert_eq!(
        waiting.receive(owner, Access::Current, dispatch, Reply::Gone),
        Outcome::Discard
    );
    Ok(())
}

#[test]
fn stopped_pages() -> io::Result<()> {
    let desktop = ACTIVE.subscription;
    let headless = Subscription(2);
    let mut desktop_trace = String::new();
    for (subscription, peer) in [(desktop, headless), (headless, desktop)] {
        let active = Dispatch {
            subscription,
            ..ACTIVE
        };
        let mut trace = String::new();
        for read in [
            Read::Snapshot {
                from: HERE,
                fixed: WATERMARK,
            },
            Read::Changes(HERE),
        ] {
            let batch = Batch {
                active,
                read,
                earlier: match read {
                    Read::Snapshot { .. } => &[PREVIOUS],
                    Read::Changes(_) => &[WATERMARK, PREVIOUS],
                },
                remaining: 2,
            };
            sequence(&batch, peer, &mut trace)?;
        }
        assert_eq!(trace, "XRRRRDRRRRDRRRRGRRRRDRDDGB".repeat(2));
        if subscription == desktop {
            desktop_trace = trace;
        } else {
            assert_eq!(trace, desktop_trace);
        }
    }
    writeln!(io::stdout().lock(), "stopped-pages-v1 {desktop_trace}")
}
```
