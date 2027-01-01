# Independent Rust trial for repeated proof challenges

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Authorisation](authorisation.md#proof-retries) · [Saved changes](save-trial.md)

For both clients, issue a decision only for the outstanding original
request. The caller has already checked the response origin, correlated
it with that request and applied any mandatory delay. A session represents
one authorised client, binding and signer. A different grant, client or
signer cannot continue the attempt. The caller retains the attempt across intervening
token requests and carries forward any delivery retries already spent.

Each `ProveAgain` requires a fresh proof, even for the same nonce. Its
ordinal is local to this example. The synthetic numbers are neither
proofs nor wire identifiers. The first request uses round zero. The next
two challenges can advance the round. A third challenge closes the
attempt. Surface `Stop` to the user and require review for `Reconcile`.
Neither decision schedules another request. A lost reply leaves this
challenge path. Apply the separate rotation or delivery recovery rules.

Check token, [revocation](authorisation.md#device-revocation) and inventory
challenges for both clients. Revocation uses the authorisation server's
nonce and its own retry budget. Every retry still targets revocation.
After a lost response, stop and report that remote withdrawal remains
unconfirmed. The authenticated Depot page remains available after key loss.

The five tests cover changing and repeated nonces, separate
endpoint state, invalid replies, changed identity and the remaining
delivery budget. A pending edit supplies the same operation, target,
base and bytes on every retry. The example runs without keys, signing,
HTTP, credential storage or any change to D7.

## Reproduction

Use the [save trial](save-trial.md#reproduction) in the same isolated
Rust 1.100.1 scratch package. Save the block below as
`tests/save/challenge.rs`. Append a blank line followed by
`#[path = "save/challenge.rs"]` and then `mod challenge;` on its own
line at the end of `tests/save.rs`. Run the same offline checks.
The save test binary should report 13 passing tests including five
under `challenge::`.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local decisions on decoded challenges for one outstanding request.

use std::time::Duration;

use super::{Binding, Change, Delivery, FIRST, Failure, Generation, Grant, OWNER, Pending};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Client {
    Desktop,
    Headless,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Context {
    client: Client,
    binding: Binding,
    signer: Signer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Signer(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Endpoint {
    Authorisation,
    Resource,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Nonce(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ProofRound(u8);

#[derive(Debug, Eq, PartialEq)]
struct Session {
    context: Context,
    authorisation: Option<Nonce>,
    resource: Option<Nonce>,
}

impl Session {
    fn new(context: Context) -> Self {
        Self {
            context,
            authorisation: None,
            resource: None,
        }
    }

    fn for_endpoint(&self, endpoint: Endpoint) -> Option<Nonce> {
        match endpoint {
            Endpoint::Authorisation => self.authorisation,
            Endpoint::Resource => self.resource,
        }
    }

    fn remember(&mut self, endpoint: Endpoint, nonce: Nonce) {
        match endpoint {
            Endpoint::Authorisation => self.authorisation = Some(nonce),
            Endpoint::Resource => self.resource = Some(nonce),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Request {
    Token,
    Revoke,
    Inventory(Change),
}

impl Request {
    fn endpoint(self) -> Endpoint {
        match self {
            Self::Token | Self::Revoke => Endpoint::Authorisation,
            Self::Inventory(_) => Endpoint::Resource,
        }
    }
}

#[derive(Clone, Copy)]
enum Reply {
    Challenge(Endpoint, Nonce),
    MissingNonce,
    Lost,
    Redirect,
    Denied,
}

#[derive(Debug, Eq, PartialEq)]
enum Outcome {
    ProveAgain(Request, Nonce, ProofRound),
    Stop,
    Reconcile,
}

struct Attempt {
    origin: Context,
    request: Request,
    retries: u8,
    round: Option<ProofRound>,
}

impl Attempt {
    fn new(origin: Context, request: Request) -> Self {
        Self {
            origin,
            request,
            retries: 0,
            round: Some(ProofRound(0)),
        }
    }

    fn respond(
        &mut self,
        session: &mut Session,
        reply: Reply,
        generation: Generation,
        age: Duration,
    ) -> Outcome {
        const MAX_PROOF_RETRIES: u8 = 2;
        let Some(ProofRound(round)) = self.round.take() else {
            return Outcome::Stop;
        };
        let Reply::Challenge(endpoint, nonce) = reply else {
            return Outcome::Stop;
        };
        if session.context != self.origin
            || endpoint != self.request.endpoint()
            || round >= MAX_PROOF_RETRIES
        {
            return Outcome::Stop;
        }
        if let Request::Inventory(change) = self.request {
            let due = Failure::Temporary {
                earliest: Duration::ZERO,
            };
            match Pending(change).retry(
                Some(session.context.binding),
                generation,
                due,
                self.retries,
                age,
            ) {
                Delivery::Stop | Delivery::Wait => return Outcome::Stop,
                Delivery::Reconcile => return Outcome::Reconcile,
                Delivery::Send(_) => self.retries += 1,
            }
        }
        let next = ProofRound(round + 1);
        self.round = Some(next);
        session.remember(endpoint, nonce);
        Outcome::ProveAgain(self.request, nonce, next)
    }
}

const REQUESTS: [Request; 3] = [Request::Revoke, Request::Token, Request::Inventory(FIRST)];
const CLIENTS: [Client; 2] = [Client::Desktop, Client::Headless];

fn context(client: Client) -> Context {
    Context {
        client,
        binding: OWNER,
        signer: Signer(1),
    }
}

fn challenge(endpoint: Endpoint, value: u8) -> Reply {
    Reply::Challenge(endpoint, Nonce(value))
}

#[test]
fn third_challenge_stops_each_original_request() {
    for client in CLIENTS {
        for request in REQUESTS {
            let origin = context(client);
            let mut session = Session::new(origin);
            let mut attempt = Attempt::new(origin, request);
            let endpoint = request.endpoint();
            for number in 1..=4 {
                let actual = attempt.respond(
                    &mut session,
                    challenge(endpoint, number),
                    FIRST.generation,
                    Duration::ZERO,
                );
                let expected = if number <= 2 {
                    Outcome::ProveAgain(request, Nonce(number), ProofRound(number))
                } else {
                    Outcome::Stop
                };
                assert_eq!(actual, expected);
            }
        }
    }
}

#[test]
fn separate_challenges_cannot_reset_an_inventory_request() {
    for client in CLIENTS {
        let origin = context(client);
        let mut session = Session::new(origin);
        let request = Request::Inventory(FIRST);
        let mut edit = Attempt::new(origin, request);
        for round in 1..=2 {
            assert_eq!(
                edit.respond(
                    &mut session,
                    challenge(Endpoint::Resource, 7),
                    FIRST.generation,
                    Duration::ZERO
                ),
                Outcome::ProveAgain(request, Nonce(7), ProofRound(round))
            );
            let mut login = Attempt::new(origin, Request::Token);
            assert_eq!(
                login.respond(
                    &mut session,
                    challenge(Endpoint::Authorisation, 9),
                    FIRST.generation,
                    Duration::ZERO
                ),
                Outcome::ProveAgain(Request::Token, Nonce(9), ProofRound(1))
            );
            assert_eq!(session.for_endpoint(Endpoint::Resource), Some(Nonce(7)));
            assert_eq!(
                session.for_endpoint(Endpoint::Authorisation),
                Some(Nonce(9))
            );
        }
        assert_eq!(
            edit.respond(
                &mut session,
                challenge(Endpoint::Resource, 10),
                FIRST.generation,
                Duration::ZERO
            ),
            Outcome::Stop
        );
    }
}

#[test]
fn invalid_challenges_and_lost_replies_do_not_issue_proofs() {
    for client in CLIENTS {
        let origin = context(client);
        for (request, wrong) in [
            (Request::Token, Endpoint::Resource),
            (Request::Revoke, Endpoint::Resource),
            (Request::Inventory(FIRST), Endpoint::Authorisation),
        ] {
            for reply in [
                challenge(wrong, 1),
                Reply::MissingNonce,
                Reply::Lost,
                Reply::Redirect,
                Reply::Denied,
            ] {
                let mut session = Session::new(origin);
                let mut attempt = Attempt::new(origin, request);
                for input in [reply, challenge(request.endpoint(), 2)] {
                    assert_eq!(
                        attempt.respond(&mut session, input, FIRST.generation, Duration::ZERO),
                        Outcome::Stop
                    );
                }
                assert_eq!(session, Session::new(origin));
            }
        }
    }
}

#[test]
fn other_clients_and_pairings_cannot_replace_the_challenge() {
    for client in CLIENTS {
        let origin = context(client);
        let peer = Context {
            binding: Binding {
                grant: Grant(20),
                ..OWNER
            },
            ..origin
        };
        let replacement = Context {
            signer: Signer(2),
            ..origin
        };
        for current in [
            peer,
            replacement,
            context(Client::Desktop),
            context(Client::Headless),
        ] {
            if current == origin {
                continue;
            }
            for request in REQUESTS {
                let mut session = Session::new(current);
                let mut attempt = Attempt::new(origin, request);
                assert_eq!(
                    attempt.respond(
                        &mut session,
                        challenge(request.endpoint(), 1),
                        FIRST.generation,
                        Duration::ZERO
                    ),
                    Outcome::Stop
                );
                assert_eq!(session, Session::new(current));
            }
        }
    }
}

#[test]
fn proof_retries_cannot_extend_delivery_limits() {
    for client in CLIENTS {
        let origin = context(client);
        let request = Request::Inventory(FIRST);
        for (prior, generation, age) in [
            (3, FIRST.generation, Duration::ZERO),
            (0, Generation(7), Duration::ZERO),
            (0, FIRST.generation, Duration::from_hours(24)),
        ] {
            let mut session = Session::new(origin);
            let mut attempt = Attempt::new(origin, request);
            attempt.retries = prior;
            assert_eq!(
                attempt.respond(
                    &mut session,
                    challenge(Endpoint::Resource, 1),
                    generation,
                    age
                ),
                Outcome::Reconcile
            );
            assert_eq!(session, Session::new(origin));
        }
        let mut session = Session::new(origin);
        let mut attempt = Attempt::new(origin, request);
        attempt.retries = 2;
        let reply = challenge(Endpoint::Resource, 1);
        assert_eq!(
            attempt.respond(&mut session, reply, FIRST.generation, Duration::ZERO),
            Outcome::ProveAgain(request, Nonce(1), ProofRound(1))
        );
        assert_eq!(
            attempt.respond(&mut session, reply, FIRST.generation, Duration::ZERO),
            Outcome::Reconcile
        );
    }
}
```
