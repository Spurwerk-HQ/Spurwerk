# Comparing proof retries with Depot receipts

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Proof retries](authorisation.md#proof-retries) · [Run the comparison](comparison-checks.md#proof-challenges)

A fresh proof can authenticate another attempt to deliver a saved edit.
It cannot extend the retry budget or change the edit. The client must
also stop when the inventory generation changes or the receipt window ends.

Start with an approved Collection save. Use instance 1, inventory 2, user 3,
installation 4, grant 5, generation 6 and operation 7. The change addresses
record 8 at revision 9 with the four bytes `edit`. Assume the first submission
and the server commit coincide. The [save trial](save-trial.md#retrying-a-saved-change)
and [delivery trial](delivery-trial.md) explain the two clocks.

## Independent observations

The [Depot test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/f99396bd18beaa4d295fd5470cbb6633386269554bfc1985c7ea211ea3fd6dc0/crates/inventory-policy/tests/replay/challenges.rs)
probes both fresh proofs even when the client would stop. Each probe checks
the existing receipt and then repeats the identical proof. **C** confirms
receipt 10, **G** requires reconciliation before lookup after restoration,
**R** requires reconciliation after finding an expired receipt and **D**
rejects a duplicate before lookup. These are synthetic observations.
A confirmed response would finish a real delivery. The comparison treats
each permitted round as a separate possible point of success.

Use desktop then headless. For each client use age zero, one nanosecond
before 24 hours and exactly 24 hours. For each age test the original
generation then generation 7. The resulting twelve rows each supply two
pairs of decisions. Only **CD** can accompany a permitted retry.

For each row, use the same nonce four times, then four distinct nonces.
In each case start separate attempts with zero through three delivery
retries already spent. An intervening token challenge must preserve both
the resource nonce and delivery budget. **1** and **2** count fresh proof
rounds, **R** requests reconciliation and **S** stops. Each sequence has
four positions, including attempts after a terminal decision.

| State at the first challenge | Expected decisions |
|---|---|
| Current and unexpired, zero or one retry spent | 12SS |
| Current and unexpired, two spent | 1RSS |
| Three spent, restored or expired | RSSS |

## Reproduction

Use the [challenge trial](challenge-trial.md#reproduction) in the isolated
Rust 1.100.1 package. The owner's exception covers only this offline
comparison. Save the block below as `tests/save/joint.rs`. Append a blank
line, then `#[path = "joint.rs"]` and `mod joint;` on separate lines at
the end of `tests/save/challenge.rs`. Run the [comparison blocks](comparison-checks.md)
in order before testing the full package. The save binary then has 14 tests.
The fixture contains only 48 ASCII decisions. No keys, network access,
live exchange or change to D7 is involved.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare pending inventory retries with independent Depot receipt decisions.

use std::io::{self, Write as _};
use std::time::Duration;

use super::{Attempt, CLIENTS, Context, Endpoint, Nonce, Outcome, ProofRound, Request, Session};
use crate::{Action, Change, FIRST, Generation, Record, Revision, Save};

const RECEIPTS: &[u8; 48] = include_bytes!("../../challenges.bin");

struct Scenario<'a> {
    origin: Context,
    age: Duration,
    generation: Generation,
    receipts: &'a [u8; 4],
}

impl Scenario<'_> {
    fn decisions(&self, request: Request, spent: u8, nonces: [u8; 4]) -> [u8; 4] {
        let mut attempt = Attempt::new(self.origin, request);
        attempt.retries = spent;
        let mut session = Session::new(self.origin);
        let mut responses = self.receipts.as_chunks::<2>().0.iter();
        let mut rounds = 0;
        let decisions = nonces.map(|value| {
            let reply = super::challenge(Endpoint::Resource, value);
            match attempt.respond(&mut session, reply, self.generation, self.age) {
                Outcome::Reconcile => b'R',
                Outcome::Stop => b'S',
                Outcome::ProveAgain(action, nonce, round) => {
                    rounds += 1;
                    assert_eq!(action, request);
                    assert_eq!(nonce, Nonce(value));
                    assert_eq!(round, ProofRound(rounds));
                    assert_eq!(responses.next(), Some(b"CD"));
                    self.check_token_challenge(&mut session, nonce);
                    b'0' + rounds
                }
            }
        });
        assert_eq!(attempt.retries, spent + rounds);
        decisions
    }

    fn check_token_challenge(&self, session: &mut Session, resource: Nonce) {
        let mut token = Attempt::new(self.origin, Request::Token);
        let reply = super::challenge(Endpoint::Authorisation, 9);
        assert_eq!(
            token.respond(session, reply, self.generation, self.age),
            Outcome::ProveAgain(Request::Token, Nonce(9), ProofRound(1))
        );
        assert_eq!(session.for_endpoint(Endpoint::Resource), Some(resource));
        assert_eq!(
            session.for_endpoint(Endpoint::Authorisation),
            Some(Nonce(9))
        );
    }
}

#[test]
fn proof_receipts() -> io::Result<()> {
    let edit = Change {
        record: Record(8),
        base: Revision(9),
        bytes: b"edit",
        ..FIRST
    };
    let actions = [Action::Mark, Action::Approve];
    let pending = crate::save(edit, &actions, Save::Collection)
        .ok_or_else(|| io::Error::other("missing approved save"))?;
    assert_eq!(pending.0, edit);
    let request = Request::Inventory(pending.0);
    let day = Duration::from_hours(24);
    let last = day
        .checked_sub(Duration::from_nanos(1))
        .ok_or_else(|| io::Error::other("invalid deadline"))?;
    let mut rows = RECEIPTS.as_chunks::<4>().0.iter();
    let mut trace = String::new();
    for client in CLIENTS {
        for age in [Duration::ZERO, last, day] {
            for generation in [FIRST.generation, Generation(7)] {
                let receipts = rows
                    .next()
                    .ok_or_else(|| io::Error::other("missing receipt row"))?;
                let expected = if generation != edit.generation {
                    b"GDGD"
                } else if age >= day {
                    b"RDRD"
                } else {
                    b"CDCD"
                };
                assert_eq!(receipts, expected);
                let scenario = Scenario {
                    origin: super::context(client),
                    age,
                    generation,
                    receipts,
                };
                for nonces in [[7; 4], [1, 2, 3, 4]] {
                    for spent in 0..=3 {
                        let decisions = scenario.decisions(request, spent, nonces);
                        let allowed = if age >= day || generation != edit.generation {
                            0
                        } else {
                            (3 - spent).min(2)
                        };
                        assert_eq!(
                            decisions
                                .iter()
                                .filter(|byte| byte.is_ascii_digit())
                                .count(),
                            usize::from(allowed)
                        );
                        trace.extend(decisions.map(char::from));
                    }
                }
            }
        }
    }
    assert_eq!(rows.next(), None);
    writeln!(io::stdout().lock(), "challenges-v1 {trace}")
}
```
