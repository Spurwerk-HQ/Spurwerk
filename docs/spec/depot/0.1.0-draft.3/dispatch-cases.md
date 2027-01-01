# Inventory reply correlation in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md#responses-and-retries) · [Decoded response](inventory-replies.md) · [Joint comparison](comparison-suite.md)

## Local identity of a send

Correlate the final reply or loss notification before the
[challenge decision](inventory-replies.md). Keep a local ticket with
the callback for that send. Only its first matching completion may
consume a round. A repeated nonce is valid on a new challenge.
The nonce, saved operation, session context and round number therefore
cannot identify the callback. Distinguish two attempts even when all
these values match.

For the single-threaded trial compare the [allocation identity](https://doc.rust-lang.org/std/rc/struct.Rc.html#method.ptr_eq)
of two handles. A pending callback keeps its allocation alive. A retry
replaces the active handle. Drop the whole dispatch on cancellation,
disconnection or replacement. Keep the handle local to the original
session. Never transmit or persist it.

Start with the retries already spent. On every matching completion the
caller supplies the [currently authorised edit](../0.1.0-draft.2/save-trial.md),
generation and total age. Compare the binding, operation, record, base,
generation and bytes. Loss of permission closes the attempt before a
nonce can change. A later grant cannot revive that ticket.
The caller still checks origin, transport deadlines, signing limits,
headers and the [problem body](raw-inventory.md) separately.

The outcome of a foreign or late callback is absent. Leave the active
request, both nonce slots and delivery budget untouched. A current loss
ends challenge processing. Check for an existing outcome through the
[recovery procedure](recovery-checks.md) before resending. A terminal
decision cannot authorise another proof. See [RFC 9449 §9](https://www.rfc-editor.org/rfc/rfc9449.html#section-9)
for resource server challenges. Both sources checked on 24 December 2026.
The local handle adds no field to D7.

## Joint cases

The [procedure](comparison-setup.md) adds this module below the decoded
inventory tests. Run all six cases on desktop and headless with synthetic
callbacks. Compare a duplicate on round zero with a genuine repeated
challenge on round one. Include reversed delivery between equal attempts,
a replaced dispatch, an unrelated signer, loss, restore, an invalid reply
changed rights and partially spent or exhausted delivery limits. No connection or real proof is
involved.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Correlate final replies and lost deliveries with one active inventory request.

use std::rc::Rc;
use std::time::Duration;

use super::super::{Binding, Change, Client, Grant};
use super::{
    Attempt, CLIENTS, Context, EXAMPLE, Endpoint, FIRST, Generation, Nonce, Outcome, ProofRound,
    Reply, Request, Response, Session, Signer, context,
};

struct Ticket(Rc<()>);

#[derive(Clone, Copy)]
enum Event<'a> {
    Final(Response<'a>),
    Lost,
}

#[derive(Clone, Copy)]
struct Current {
    authorised: Option<Change>,
    generation: Generation,
    age: Duration,
}

const CURRENT: Current = Current {
    authorised: Some(FIRST),
    generation: FIRST.generation,
    age: Duration::ZERO,
};

const CHALLENGE: Event<'static> = Event::Final(EXAMPLE);

struct Dispatch {
    attempt: Attempt,
    identity: Rc<()>,
}

impl Dispatch {
    fn start(origin: Context, change: Change, retries: u8) -> Self {
        let mut attempt = Attempt::new(origin, Request::Inventory(change));
        attempt.retries = retries;
        Self {
            attempt,
            identity: Rc::new(()),
        }
    }

    fn ticket(&self) -> Ticket {
        Ticket(Rc::clone(&self.identity))
    }

    fn finish(
        &mut self,
        ticket: &Ticket,
        session: &mut Session,
        event: Event<'_>,
        current: Current,
    ) -> Option<Outcome> {
        let Current {
            generation, age, ..
        } = current;
        self.attempt.round?;
        if !Rc::ptr_eq(&self.identity, &ticket.0) || session.context != self.attempt.origin {
            return None;
        }
        if current.authorised.is_none_or(|change| {
            change.binding != session.context.binding
                || Request::Inventory(change) != self.attempt.request
        }) {
            return Some(
                self.attempt
                    .respond(session, Reply::Denied, generation, age),
            );
        }
        let outcome = match event {
            Event::Final(response) => self.attempt.receive(session, &response, generation, age),
            Event::Lost => self.attempt.respond(session, Reply::Lost, generation, age),
        };
        if let Outcome::ProveAgain(..) = outcome {
            self.identity = Rc::new(());
        }
        Some(outcome)
    }
}

fn saved(origin: Context) -> Dispatch {
    Dispatch::start(origin, FIRST, 0)
}

fn retry(edit: &mut Dispatch, session: &mut Session, round: ProofRound) -> Ticket {
    let ticket = edit.ticket();
    assert_eq!(
        edit.finish(&ticket, session, CHALLENGE, CURRENT),
        Some(Outcome::ProveAgain(
            Request::Inventory(FIRST),
            Nonce(2),
            round
        ))
    );
    ticket
}

fn late(edit: &mut Dispatch, stale: &Ticket, session: &mut Session) {
    let current = edit.ticket();
    let resource = session.for_endpoint(Endpoint::Resource);
    let auth = session.for_endpoint(Endpoint::Authorisation);
    let retries = edit.attempt.retries;
    let round = edit.attempt.round;
    let denial = Response {
        challenges: &["DPoP"],
        nonces: &[Nonce(9)],
        ..EXAMPLE
    };
    for event in [
        CHALLENGE,
        Event::Final(denial),
        Event::Final(Response {
            cache: &[],
            ..denial
        }),
        Event::Lost,
    ] {
        assert_eq!(edit.finish(stale, session, event, CURRENT), None);
        assert!(Rc::ptr_eq(&edit.ticket().0, &current.0));
        assert_eq!(edit.attempt.round, round);
        assert_eq!(edit.attempt.retries, retries);
        assert_eq!(session.for_endpoint(Endpoint::Resource), resource);
        assert_eq!(session.for_endpoint(Endpoint::Authorisation), auth);
    }
}

#[test]
fn old_dispatch_must_not_consume_the_live_round() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        session.remember(Endpoint::Authorisation, Nonce(1));
        let mut edit = saved(origin);
        let first = edit.ticket();
        for number in 1..=2 {
            let ticket = retry(&mut edit, &mut session, ProofRound(number));
            late(&mut edit, &ticket, &mut session);
        }
        late(&mut edit, &first, &mut session);
        let last = edit.ticket();
        let reply = Response {
            nonces: &[Nonce(3)],
            ..EXAMPLE
        };
        assert_eq!(
            edit.finish(&last, &mut session, Event::Final(reply), CURRENT),
            Some(Outcome::Stop)
        );
        assert_eq!(edit.finish(&last, &mut session, CHALLENGE, CURRENT), None);
        assert!(edit.attempt.round.is_none());
        assert_eq!(session.for_endpoint(Endpoint::Resource), Some(Nonce(3)));
        assert_eq!(
            session.for_endpoint(Endpoint::Authorisation),
            Some(Nonce(1))
        );
    }
}

#[test]
fn identical_attempts_and_replacements_keep_separate_callbacks() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        let mut first = saved(origin);
        let old = first.ticket();
        let mut second = saved(origin);
        late(&mut second, &old, &mut session);
        late(&mut first, &second.ticket(), &mut session);
        drop(first);
        let mut replacement = saved(origin);
        late(&mut replacement, &old, &mut session);
        let ticket = replacement.ticket();
        let peer = match client {
            Client::Desktop => Client::Headless,
            Client::Headless => Client::Desktop,
        };
        for other in [
            Context {
                signer: Signer(2),
                ..origin
            },
            Context {
                client: peer,
                ..origin
            },
            Context {
                binding: Binding {
                    grant: Grant(8),
                    ..origin.binding
                },
                ..origin
            },
        ] {
            let mut foreign = Session::new(other);
            assert_eq!(
                replacement.finish(&ticket, &mut foreign, CHALLENGE, CURRENT),
                None
            );
            assert_eq!(foreign, Session::new(other));
        }
        assert_eq!(
            replacement.finish(&ticket, &mut session, CHALLENGE, CURRENT),
            Some(Outcome::ProveAgain(
                Request::Inventory(FIRST),
                Nonce(2),
                ProofRound(1)
            ))
        );
    }
}

#[test]
fn loss_restore_and_invalid_responses_retire_the_dispatch() {
    for client in CLIENTS {
        let origin = context(client);
        for (event, generation) in [
            (Event::Lost, FIRST.generation),
            (CHALLENGE, Generation(7)),
            (
                Event::Final(Response {
                    nonces: &[],
                    ..EXAMPLE
                }),
                FIRST.generation,
            ),
        ] {
            let mut session = Session::new(origin);
            let mut edit = saved(origin);
            let ticket = edit.ticket();
            assert_eq!(
                edit.finish(
                    &ticket,
                    &mut session,
                    event,
                    Current {
                        generation,
                        ..CURRENT
                    }
                ),
                Some(Outcome::Stop)
            );
            assert_eq!(edit.finish(&ticket, &mut session, CHALLENGE, CURRENT), None);
            assert!(edit.attempt.round.is_none());
            assert_eq!(session, Session::new(origin));
        }
    }
}

#[test]
fn preserve_the_remaining_delivery_budget_and_reconciliation_deadline() {
    for client in CLIENTS {
        let origin = context(client);
        for (retries, age) in [(3, Duration::ZERO), (0, Duration::from_hours(24))] {
            let mut session = Session::new(origin);
            let mut edit = Dispatch::start(origin, FIRST, retries);
            let ticket = edit.ticket();
            assert_eq!(
                edit.finish(&ticket, &mut session, CHALLENGE, Current { age, ..CURRENT }),
                Some(Outcome::Reconcile)
            );
            assert!(edit.attempt.round.is_none());
        }
    }
}

#[test]
fn restored_permission_cannot_revive_a_refused_dispatch() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        let change = Change {
            binding: Binding {
                grant: Grant(8),
                ..FIRST.binding
            },
            ..FIRST
        };
        let mut other = Dispatch::start(origin, change, 0);
        let ticket = other.ticket();
        let mismatched = Current {
            authorised: Some(change),
            ..CURRENT
        };
        assert_eq!(
            other.finish(&ticket, &mut session, CHALLENGE, mismatched),
            Some(Outcome::Stop)
        );
        assert_eq!(session, Session::new(origin));
        for authorised in [
            None,
            Some(Change {
                bytes: b"another edit",
                ..FIRST
            }),
            Some(Change {
                operation: crate::Operation(8),
                ..FIRST
            }),
            Some(Change {
                binding: Binding {
                    grant: Grant(8),
                    ..FIRST.binding
                },
                ..FIRST
            }),
        ] {
            let mut session = Session::new(origin);
            let mut edit = saved(origin);
            let _first = retry(&mut edit, &mut session, ProofRound(1));
            let active = edit.ticket();
            let reply = Event::Final(Response {
                nonces: &[Nonce(5)],
                ..EXAMPLE
            });
            assert_eq!(
                edit.finish(
                    &active,
                    &mut session,
                    reply,
                    Current {
                        authorised,
                        ..CURRENT
                    }
                ),
                Some(Outcome::Stop)
            );
            assert_eq!(edit.finish(&active, &mut session, reply, CURRENT), None);
            assert_eq!(session.resource, Some(Nonce(2)));
        }
    }
}

#[test]
fn one_remaining_delivery_retry_survives_a_stale_response() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        let mut edit = Dispatch::start(origin, FIRST, 2);
        let ticket = retry(&mut edit, &mut session, ProofRound(1));
        late(&mut edit, &ticket, &mut session);
        let next = edit.ticket();
        assert_eq!(
            edit.finish(&next, &mut session, CHALLENGE, CURRENT),
            Some(Outcome::Reconcile)
        );
        assert!(edit.attempt.round.is_none());
    }
}
```
