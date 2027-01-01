# Inventory authentication replies in draft.3

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md#responses-and-retries) · [Response controls](inventory-controls.md) · [Joint comparison](comparison-suite.md)

## Scope

Use only the synthetic fields below. The [dispatch trial](dispatch-cases.md)
correlates saved edit callbacks with the outstanding send before invoking
this decision. The caller has already checked the origin and
limits, decoded the headers and validated any problem against the
[exchange schema](exchange.json). Preserve occurrences of each header.
Nonce markers stand for individually valid values. Compare Depot's
canonical challenges and cache directive in this fixture. This is
neither an HTTP parser nor a signature verifier.

Test the 401 refusal for a bodyless HEAD and the eleven inventory
operations requiring a problem. Reject inconsistent statuses, incorrect
bodies, missing fields, duplicate values and other schemes.
A new nonce alone never permits another request. A valid final denial
updates the inventory nonce and closes the edit. The authorisation
nonce belongs to a separate endpoint. A malformed response closes
the selected edit without storing anything. The third valid challenge
updates the nonce but exhausts the two retries. A late reply cannot
reopen it or change the value from the final denial.

## Reproduction

The [preparation procedure](comparison-setup.md) adds this block as
`tests/save/inventory.rs` to the [challenge trial](../0.1.0-draft.2/challenge-trial.md).
Run the six tests and compare the sixteen positions from
`challenge::inventory::response_decisions` with the [independent
description check](inventory-controls.md#compare-decoded-decisions).
For the saved edit on desktop and headless, only a valid challenge
enters the existing retry decision with its original generation,
elapsed time and remaining budget. Disconnect and restore handling
also require the [separate recovery cases](recovery-checks.md).

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inventory authentication decisions for decoded draft.3 responses.

use std::io::{self, Write as _};
use std::time::Duration;

use super::{
    Attempt, CLIENTS, Context, Endpoint, FIRST, Generation, Nonce, Outcome, ProofRound, Reply,
    Request, Session, Signer, context,
};

#[derive(Clone, Copy)]
enum Operation {
    Offset,
    Other,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Body {
    Empty,
    Problem { kind: &'static str, status: u16 },
}

#[derive(Clone, Copy)]
struct Response<'a> {
    status: u16,
    challenges: &'a [&'a str],
    nonces: &'a [Nonce],
    cache: &'a [&'a str],
    body: Body,
}

#[derive(Debug, Eq, PartialEq)]
enum Decision {
    Stop(Nonce),
    Challenge(Nonce),
}

const AUTHENTICATION: Body = Body::Problem {
    kind: "urn:spurwerk:depot:authentication",
    status: 401,
};

const EXAMPLE: Response<'static> = Response {
    status: 401,
    challenges: &["DPoP error=\"use_dpop_nonce\""],
    nonces: &[Nonce(2)],
    cache: &["no-store"],
    body: AUTHENTICATION,
};

impl Response<'_> {
    fn check(&self, operation: Operation) -> Option<Decision> {
        let [nonce] = self.nonces else { return None };
        if self.status != 401 || self.cache != ["no-store"] {
            return None;
        }
        let expected = match operation {
            Operation::Offset => Body::Empty,
            Operation::Other => AUTHENTICATION,
        };
        if self.body != expected {
            return None;
        }
        match self.challenges {
            ["DPoP error=\"use_dpop_nonce\""] => Some(Decision::Challenge(*nonce)),
            ["DPoP" | "DPoP error=\"invalid_token\"" | "DPoP error=\"invalid_dpop_proof\""] => {
                Some(Decision::Stop(*nonce))
            }
            _ => None,
        }
    }
}

impl Attempt {
    fn receive(
        &mut self,
        session: &mut Session,
        response: &Response<'_>,
        generation: Generation,
        age: Duration,
    ) -> Outcome {
        let Request::Inventory(change) = self.request else {
            return Outcome::Stop;
        };
        if self.round.is_none() || session.context != self.origin {
            return Outcome::Stop;
        }
        if generation != change.generation {
            return self.respond(session, Reply::Denied, generation, age);
        }
        let Some(decision) = response.check(Operation::Other) else {
            return self.respond(session, Reply::Denied, generation, age);
        };
        let (nonce, reply) = match decision {
            Decision::Challenge(nonce) => (nonce, Reply::Challenge(Endpoint::Resource, nonce)),
            Decision::Stop(nonce) => (nonce, Reply::Denied),
        };
        session.remember(Endpoint::Resource, nonce);
        self.respond(session, reply, generation, age)
    }
}

#[test]
fn response_decisions() -> io::Result<()> {
    let mut trace = String::new();
    for operation in [Operation::Other, Operation::Offset] {
        for challenge in [
            "DPoP",
            "DPoP error=\"invalid_token\"",
            "DPoP error=\"invalid_dpop_proof\"",
            "DPoP error=\"use_dpop_nonce\"",
        ] {
            for body in [Body::Empty, AUTHENTICATION] {
                let response = Response {
                    challenges: &[challenge],
                    body,
                    ..EXAMPLE
                };
                trace.push(match response.check(operation) {
                    None => 'X',
                    Some(Decision::Stop(Nonce(2))) => 'S',
                    Some(Decision::Challenge(Nonce(2))) => 'C',
                    Some(other) => {
                        return Err(io::Error::other(format!("unexpected nonce {other:?}")));
                    }
                });
            }
        }
    }
    assert_eq!(trace, "XSXSXSXCSXSXSXCX");
    writeln!(io::stdout().lock(), "inventory-v3 {trace}")
}

#[test]
fn malformed_replies_never_supply_a_retry_nonce() {
    let challenge = "DPoP error=\"use_dpop_nonce\"";
    for operation in [Operation::Other, Operation::Offset] {
        let body = match operation {
            Operation::Offset => Body::Empty,
            Operation::Other => AUTHENTICATION,
        };
        let valid = Response { body, ..EXAMPLE };
        for reply in [
            Response {
                challenges: &[],
                ..valid
            },
            Response {
                challenges: &[challenge, challenge],
                ..valid
            },
            Response {
                challenges: &["DPoP", challenge],
                ..valid
            },
            Response {
                challenges: &["Bearer error=\"use_dpop_nonce\""],
                ..valid
            },
            Response {
                challenges: &["DPoP error=\"other\""],
                ..valid
            },
            Response {
                nonces: &[],
                ..valid
            },
            Response {
                nonces: &[Nonce(2), Nonce(2)],
                ..valid
            },
            Response {
                nonces: &[Nonce(2), Nonce(3)],
                ..valid
            },
            Response {
                cache: &[],
                ..valid
            },
            Response {
                cache: &["public"],
                ..valid
            },
            Response {
                cache: &["no-store", "public"],
                ..valid
            },
        ] {
            assert_eq!(reply.check(operation), None);
        }
        for status in 100..=599 {
            if status != 401 {
                assert_eq!(Response { status, ..valid }.check(operation), None);
            }
        }
    }
    for body in [
        Body::Problem {
            kind: "urn:spurwerk:depot:busy",
            status: 401,
        },
        Body::Problem {
            kind: "urn:spurwerk:depot:authentication",
            status: 503,
        },
    ] {
        assert_eq!(Response { body, ..EXAMPLE }.check(Operation::Other), None);
    }
}

#[test]
fn a_new_nonce_does_not_authorise_a_retry_after_denial() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        session.remember(Endpoint::Authorisation, Nonce(1));
        let request = Request::Inventory(FIRST);
        let mut edit = Attempt::new(origin, request);
        let denied = Response {
            challenges: &["DPoP error=\"invalid_token\""],
            nonces: &[Nonce(3)],
            ..EXAMPLE
        };
        assert_eq!(
            edit.receive(&mut session, &EXAMPLE, FIRST.generation, Duration::ZERO),
            Outcome::ProveAgain(request, Nonce(2), ProofRound(1))
        );
        assert_eq!(
            edit.receive(&mut session, &denied, FIRST.generation, Duration::ZERO),
            Outcome::Stop
        );
        assert_eq!(
            edit.receive(&mut session, &EXAMPLE, FIRST.generation, Duration::ZERO),
            Outcome::Stop
        );
        assert_eq!(session.for_endpoint(Endpoint::Resource), Some(Nonce(3)));
        assert_eq!(
            session.for_endpoint(Endpoint::Authorisation),
            Some(Nonce(1))
        );
    }
}

#[test]
fn a_malformed_challenge_closes_only_the_selected_edit() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        let mut edit = Attempt::new(origin, Request::Inventory(FIRST));
        let malformed = Response {
            nonces: &[],
            ..EXAMPLE
        };
        for response in [&malformed, &EXAMPLE] {
            assert_eq!(
                edit.receive(&mut session, response, FIRST.generation, Duration::ZERO),
                Outcome::Stop
            );
        }
        assert_eq!(session, Session::new(origin));
        let mut poll = Attempt::new(origin, Request::Token);
        assert_eq!(
            poll.receive(&mut session, &EXAMPLE, FIRST.generation, Duration::ZERO),
            Outcome::Stop
        );
        assert_eq!(session, Session::new(origin));
        assert_eq!(
            poll.respond(
                &mut session,
                Reply::Challenge(Endpoint::Authorisation, Nonce(4)),
                FIRST.generation,
                Duration::ZERO
            ),
            Outcome::ProveAgain(Request::Token, Nonce(4), ProofRound(1))
        );
    }
}

#[test]
fn restored_data_retires_the_edit_without_remembering_a_nonce() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        let mut edit = Attempt::new(origin, Request::Inventory(FIRST));
        for generation in [Generation(7), FIRST.generation] {
            assert_eq!(
                edit.receive(&mut session, &EXAMPLE, generation, Duration::ZERO),
                Outcome::Stop
            );
        }
        assert_eq!(session, Session::new(origin));
    }
}

#[test]
fn foreign_and_exhausted_challenges_cannot_restart_a_saved_edit() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        let request = Request::Inventory(FIRST);
        let mut edit = Attempt::new(origin, request);
        let other = Context {
            signer: Signer(2),
            ..origin
        };
        let mut foreign = Session::new(other);
        assert_eq!(
            edit.receive(&mut foreign, &EXAMPLE, FIRST.generation, Duration::ZERO),
            Outcome::Stop
        );
        assert_eq!(foreign, Session::new(other));
        for number in 1..=4 {
            let response = Response {
                nonces: &[Nonce(number)],
                ..EXAMPLE
            };
            let actual = edit.receive(&mut session, &response, FIRST.generation, Duration::ZERO);
            let expected = if number <= 2 {
                Outcome::ProveAgain(request, Nonce(number), ProofRound(number))
            } else {
                Outcome::Stop
            };
            assert_eq!(actual, expected);
            assert_eq!(
                session.for_endpoint(Endpoint::Resource),
                Some(Nonce(number.min(3)))
            );
        }
    }
}
```
