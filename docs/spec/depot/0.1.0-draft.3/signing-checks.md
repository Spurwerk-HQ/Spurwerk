# Rolling signature limit for desktop and headless

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-25.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md#nonces-and-reservations) · [Offline checks](checks.md) · [Pairing and renewal](pairing-checks.md)

## Client and service counts

Under [ADR-0050 rule 7](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md)
one pairing shares a single signing history across authorisation and
inventory. Count the initial proof and each signed retry even if the
reply is lost or Depot refuses the request. A renewal or a change of
nonce leaves that history intact. Depot separately counts reservations
until nonce expiry. Its occupancy cannot tell a client when to sign.

The example serialises decisions for one pairing. Each `Signed` represents
one signature at the supplied monotonic time. The interval ends at that
instant and excludes signatures exactly 60 seconds old. At capacity,
`Wait` gives the remaining time until the oldest entry expires. Several
callers may wake together. Each must check again before signing.

The caller supplies the current context and the original exclusive deadline.
After waiting, recheck authorisation, generation, delivery limits, latest
nonce and polling delay. Reuse the pending decision for the same challenge
without processing the reply twice. Never send an expired request.
The model uses `Token` for authorisation traffic and one saved inventory
change for both clients. The test covers a single process lifetime with
synthetic time and no real signing, storage or network access.

## Reproduction

In a fresh directory prepare the [dependency-free challenge trial](../0.1.0-draft.2/challenge-trial.md#reproduction)
with Rust 1.101.0. Only its decoded decisions are reused. Keep the older
body checks and their credentials outside this comparison. Save the block
as `tests/save/signing.rs`. Append a blank line, `#[path = "signing.rs"]`
and `mod signing;` on separate lines to `tests/save/challenge.rs`.
Run the [four offline checks](../0.1.0-draft.2/authorisation-trial.md#reproduction).
Require the six base tests and 19 save tests, including six under
`challenge::signing::`. Only these last six exercise the draft.3 limit.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial signing decisions for one synthetic pairing.

use std::collections::VecDeque;
use std::time::Duration;

use super::{
    Attempt, CLIENTS, Context, FIRST, Nonce, Outcome, ProofRound, Reply, Request, Session, Signer,
    challenge, context,
};
use Decision::{Expired, Refuse, Signed, Wait};

const MINUTE: Duration = Duration::from_secs(60);
const TICK: Duration = Duration::from_nanos(1);

#[derive(Debug, Eq, PartialEq)]
enum Decision {
    Signed(Request),
    Wait(Duration),
    Expired,
    Refuse,
}

struct Window {
    owner: Context,
    latest: Duration,
    issued: VecDeque<Duration>,
}

impl Window {
    fn new(owner: Context) -> Self {
        Self {
            owner,
            latest: Duration::ZERO,
            issued: VecDeque::new(),
        }
    }

    fn issue(
        &mut self,
        current: Context,
        request: Request,
        now: Duration,
        deadline: Duration,
    ) -> Decision {
        const LIMIT: usize = 1_000;
        if current != self.owner || now < self.latest {
            return Refuse;
        }
        self.latest = now;
        if now >= deadline {
            return Expired;
        }
        while let Some(&oldest) = self.issued.front() {
            let Some(age) = now.checked_sub(oldest) else {
                return Refuse;
            };
            if age < MINUTE {
                if self.issued.len() >= LIMIT {
                    return Wait(MINUTE.saturating_sub(age));
                }
                break;
            }
            self.issued.pop_front();
        }
        self.issued.push_back(now);
        Signed(request)
    }

    fn send(&mut self, request: Request, now: Duration) -> Decision {
        self.issue(self.owner, request, now, Duration::MAX)
    }

    fn burst(&mut self, count: usize, now: Duration) {
        for index in 0..count {
            assert_eq!(
                self.send(Request::Token, now),
                Signed(Request::Token),
                "request {index}"
            );
        }
    }
}

#[test]
fn the_oldest_signature_releases_exactly_one_place() {
    for client in CLIENTS {
        let mut window = Window::new(context(client));
        let first = MINUTE.saturating_sub(TICK);
        window.burst(1, first);
        window.burst(999, MINUTE);
        let release = first + Duration::from_secs(60);
        assert_eq!(window.send(Request::Revoke, MINUTE), Wait(first));
        assert_eq!(
            window.send(Request::Revoke, release.saturating_sub(TICK)),
            Wait(TICK)
        );
        assert_eq!(
            window.send(Request::Revoke, release),
            Signed(Request::Revoke)
        );
        assert_eq!(window.send(Request::Token, release), Wait(TICK));
        window.burst(999, release + TICK);
        assert_eq!(window.send(Request::Token, release + TICK), Wait(first));
    }
}

#[test]
fn challenged_writes_and_renewals_share_the_same_places() {
    for client in CLIENTS {
        let origin = context(client);
        let mut window = Window::new(origin);
        let mut session = Session::new(origin);
        let edit = Request::Inventory(FIRST);
        let mut attempt = Attempt::new(origin, edit);
        let start = Duration::ZERO;
        window.burst(997, start);
        assert_eq!(window.send(edit, start), Signed(edit));
        for round in 1..=2 {
            let outcome = attempt.respond(
                &mut session,
                challenge(edit.endpoint(), round),
                FIRST.generation,
                start,
            );
            assert_eq!(
                outcome,
                Outcome::ProveAgain(edit, Nonce(round), ProofRound(round))
            );
            assert_eq!(window.send(edit, start), Signed(edit));
        }
        assert_eq!(window.send(Request::Token, start), Wait(MINUTE));
        assert_eq!(window.send(Request::Revoke, start), Wait(MINUTE));
        assert_eq!(
            attempt.respond(
                &mut session,
                challenge(edit.endpoint(), 3),
                FIRST.generation,
                MINUTE
            ),
            Outcome::Stop
        );
        window.burst(1_000, MINUTE);
    }
}

#[test]
fn a_wait_cannot_extend_the_original_deadline() {
    for client in CLIENTS {
        let origin = context(client);
        let mut window = Window::new(origin);
        window.burst(1_000, Duration::ZERO);
        for now in [TICK, MINUTE.saturating_sub(TICK)] {
            assert_eq!(
                window.issue(origin, Request::Token, now, MINUTE),
                Wait(MINUTE.saturating_sub(now))
            );
        }
        assert_eq!(
            window.issue(origin, Request::Token, MINUTE, MINUTE),
            Expired
        );
        window.burst(1_000, MINUTE);
    }
}

#[test]
fn a_lost_reply_keeps_its_place_even_when_another_pairing_can_sign() {
    for client in CLIENTS {
        let origin = context(client);
        let other = Context {
            signer: Signer(2),
            ..origin
        };
        let mut window = Window::new(origin);
        let mut attempt = Attempt::new(origin, Request::Token);
        window.burst(999, Duration::ZERO);
        assert_eq!(
            window.send(attempt.request, Duration::ZERO),
            Signed(Request::Token)
        );
        assert_eq!(
            attempt.respond(
                &mut Session::new(origin),
                Reply::Lost,
                FIRST.generation,
                TICK
            ),
            Outcome::Stop
        );
        assert_eq!(
            window.send(Request::Token, TICK),
            Wait(MINUTE.saturating_sub(TICK))
        );
        assert_eq!(
            window.issue(other, Request::Token, MINUTE, Duration::MAX),
            Refuse
        );
        assert_eq!(
            window.send(Request::Token, TICK),
            Wait(MINUTE.saturating_sub(TICK))
        );
        Window::new(other).burst(1_000, TICK);
    }
}

#[test]
fn a_clock_regression_cannot_reopen_a_window() {
    for client in CLIENTS {
        let mut window = Window::new(context(client));
        let now = Duration::MAX.saturating_sub(TICK);
        let previous = now.saturating_sub(TICK);
        window.burst(1, previous);
        window.burst(999, now);
        assert_eq!(window.send(Request::Token, previous), Refuse);
        assert_eq!(window.send(Request::Token, Duration::ZERO), Refuse);
        assert_eq!(
            window.send(Request::Token, now),
            Wait(MINUTE.saturating_sub(TICK))
        );
    }
}

#[test]
fn a_wait_preserves_the_original_pairing_and_retry_count() {
    for client in CLIENTS {
        let origin = context(client);
        let mut window = Window::new(origin);
        let mut session = Session::new(origin);
        let edit = Request::Inventory(FIRST);
        let mut attempt = Attempt::new(origin, edit);
        window.burst(999, Duration::ZERO);
        assert_eq!(window.send(edit, TICK), Signed(edit));
        let outcome = attempt.respond(
            &mut session,
            challenge(edit.endpoint(), 1),
            FIRST.generation,
            TICK,
        );
        assert_eq!(outcome, Outcome::ProveAgain(edit, Nonce(1), ProofRound(1)));
        assert_eq!(window.send(edit, TICK), Wait(MINUTE.saturating_sub(TICK)));
        let foreign = Context {
            signer: Signer(2),
            ..origin
        };
        assert_eq!(window.issue(foreign, edit, MINUTE, Duration::MAX), Refuse);
        assert_eq!(window.send(edit, MINUTE), Signed(edit));
        assert_eq!(
            attempt.respond(
                &mut session,
                challenge(edit.endpoint(), 2),
                FIRST.generation,
                MINUTE
            ),
            Outcome::ProveAgain(edit, Nonce(2), ProofRound(2))
        );
        assert_eq!(window.send(edit, MINUTE), Signed(edit));
        window.burst(997, MINUTE);
        assert_eq!(window.send(Request::Token, MINUTE), Wait(TICK));
    }
}
```

## Controls on 23 December 2026

On Windows x86-64 all 25 tests passed with warnings denied. Repeating
the signing cases in temporary copies caught all twelve changes below.
Require a failed assertion in each run and a clean run after restoration.

- Set capacity to 999 and 1,001 in turn. Use fixed minute boundaries.
- Keep an entry exactly 60 seconds old. Clear the whole queue on the
  first expiry. Remove the newest entry instead of the oldest.
- Always return a full minute of waiting. Count inventory or revocation
  as free, one at a time.
- Accept the deadline itself. Check only the client type for identity.
  Remove the monotonicity check. For the last case move back one
  nanosecond within the recorded times as well as before the first one.
