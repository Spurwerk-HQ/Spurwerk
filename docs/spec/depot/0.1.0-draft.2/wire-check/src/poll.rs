// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local delivery of synthetic successful poll responses after a delay.

use std::rc::Rc;
use std::time::Duration;

use crate::authorisation;
use crate::fixtures::ISSUED;
use crate::reply::{self, Expected};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Client {
    Desktop,
    Headless,
}

#[derive(Clone, Debug)]
struct Ticket {
    queue: Rc<Client>,
    sequence: u64,
}

impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        // A pending ticket keeps its queue identity alive across replacement.
        Rc::ptr_eq(&self.queue, &other.queue) && self.sequence == other.sequence
    }
}

impl Eq for Ticket {}

#[derive(Debug, Eq, PartialEq)]
enum Delivery {
    Discard,
    Invalid,
    Review,
}

enum Phase {
    Closed,
    Ready,
    Sent(Duration),
}

/// The local callback queue outlives each view that receives its events.
struct CallbackQueue {
    last: Ticket,
}

impl CallbackQueue {
    fn new(client: Client) -> Self {
        Self {
            last: Ticket {
                queue: Rc::new(client),
                sequence: 0,
            },
        }
    }

    fn open(&mut self) -> Polls<'_> {
        Polls {
            current: &mut self.last,
            phase: Phase::Closed,
        }
    }
}

/// Local state for the final poll of one challenge at a time.
struct Polls<'a> {
    current: &'a mut Ticket,
    phase: Phase,
}

impl Polls<'_> {
    fn user_start(&mut self) -> Option<Ticket> {
        if !matches!(self.phase, Phase::Closed) {
            return None;
        }
        self.current.sequence = self.current.sequence.checked_add(1)?;
        self.phase = Phase::Ready;
        Some(self.current.clone())
    }

    /// The scheduler supplies a due poll and elapsed time since challenge issue.
    fn send(&mut self, ticket: &Ticket, sent: Duration) -> bool {
        if self.current != ticket || !matches!(self.phase, Phase::Ready) {
            return false;
        }
        if sent.as_secs() >= authorisation::CODE_SECONDS {
            self.phase = Phase::Closed;
            return false;
        }
        self.phase = Phase::Sent(sent);
        true
    }

    fn cancel(&mut self, ticket: &Ticket) {
        if ticket == self.current {
            self.phase = Phase::Closed;
        }
    }

    fn expire(&mut self, ticket: &Ticket, elapsed: Duration) {
        if elapsed.as_secs() >= authorisation::CODE_SECONDS {
            self.cancel(ticket);
        }
    }

    /// Review leaves credential validity, storage and server revocation to separate checks.
    fn receive(&mut self, ticket: &Ticket, arrival: Duration, body: &str) -> Delivery {
        let Phase::Sent(sent) = self.phase else {
            return Delivery::Discard;
        };
        if self.current != ticket {
            return Delivery::Discard;
        }
        self.phase = Phase::Closed;
        if arrival < sent || arrival.as_secs() >= authorisation::CODE_SECONDS {
            return Delivery::Discard;
        }
        match reply::check(Expected::Issued, body.as_bytes()) {
            Ok(()) => Delivery::Review,
            Err(_) => Delivery::Invalid,
        }
    }
}

const CLIENTS: [Client; 2] = [Client::Desktop, Client::Headless];
const FIRST_POLL: Duration = Duration::from_secs(5);
const EXPIRY: Duration = Duration::from_secs(600);
const TICK: Duration = Duration::from_nanos(1);

fn start_and_poll(polls: &mut Polls<'_>, sent: Duration) -> Ticket {
    let request = polls.user_start().expect("new challenge");
    assert!(polls.send(&request, sent));
    request
}

#[test]
fn an_in_flight_success_cannot_survive_cancellation_or_a_restart() {
    for client in CLIENTS {
        let mut queue = CallbackQueue::new(client);
        let mut polls = queue.open();
        let old = start_and_poll(&mut polls, FIRST_POLL);
        polls.cancel(&old);
        assert_eq!(polls.receive(&old, FIRST_POLL, ISSUED), Delivery::Discard);
        assert!(!polls.send(&old, FIRST_POLL));
        let fresh = polls.user_start().expect("fresh challenge");
        assert!(!polls.send(&old, FIRST_POLL));
        assert_eq!(polls.receive(&fresh, FIRST_POLL, ISSUED), Delivery::Discard);
        assert!(polls.send(&fresh, FIRST_POLL));
        assert_ne!(fresh, old);
        polls.cancel(&old);
        assert_eq!(polls.receive(&old, FIRST_POLL, ISSUED), Delivery::Discard);
        assert_eq!(polls.receive(&fresh, FIRST_POLL, ISSUED), Delivery::Review);
        assert_eq!(polls.receive(&fresh, FIRST_POLL, ISSUED), Delivery::Discard);
    }
}

#[test]
fn the_two_clients_can_have_the_same_local_sequence() {
    let mut desktop_queue = CallbackQueue::new(Client::Desktop);
    let mut desktop = desktop_queue.open();
    let mut headless_queue = CallbackQueue::new(Client::Headless);
    let mut headless = headless_queue.open();
    let left = start_and_poll(&mut desktop, FIRST_POLL);
    let right = start_and_poll(&mut headless, FIRST_POLL);
    desktop.cancel(&right);
    headless.cancel(&left);
    assert_eq!(
        desktop.receive(&right, FIRST_POLL, ISSUED),
        Delivery::Discard
    );
    assert_eq!(
        headless.receive(&left, FIRST_POLL, ISSUED),
        Delivery::Discard
    );
    assert_eq!(desktop.receive(&left, FIRST_POLL, ISSUED), Delivery::Review);
    assert_eq!(
        headless.receive(&right, FIRST_POLL, ISSUED),
        Delivery::Review
    );
}

#[test]
fn parallel_queues_of_one_build_reject_each_others_events() {
    for client in CLIENTS {
        let mut first = CallbackQueue::new(client);
        let mut second = CallbackQueue::new(client);
        let mut left = first.open();
        let mut right = second.open();
        let a = start_and_poll(&mut left, FIRST_POLL);
        let b = right.user_start().expect("parallel start");
        assert_eq!(a.sequence, b.sequence);
        assert!(!right.send(&a, FIRST_POLL));
        assert!(right.send(&b, FIRST_POLL));
        left.cancel(&b);
        right.expire(&a, EXPIRY);
        assert_eq!(left.receive(&b, FIRST_POLL, ISSUED), Delivery::Discard);
        assert_eq!(right.receive(&a, FIRST_POLL, ISSUED), Delivery::Discard);
        assert_eq!(left.receive(&a, FIRST_POLL, ISSUED), Delivery::Review);
        assert_eq!(right.receive(&b, FIRST_POLL, ISSUED), Delivery::Review);
    }
}

#[test]
fn a_reply_cannot_outlive_its_queue_and_enter_a_replacement() {
    for client in CLIENTS {
        let old = {
            let mut queue = CallbackQueue::new(client);
            start_and_poll(&mut queue.open(), FIRST_POLL)
        };
        let mut replacement = CallbackQueue::new(client);
        let mut polls = replacement.open();
        let current = start_and_poll(&mut polls, FIRST_POLL);
        assert_eq!(old.sequence, current.sequence);
        assert_eq!(polls.receive(&old, FIRST_POLL, ISSUED), Delivery::Discard);
        assert_eq!(
            polls.receive(&current, FIRST_POLL, ISSUED),
            Delivery::Review
        );
    }
}

#[test]
fn receipt_time_decides_at_the_original_challenge_deadline() {
    let sent = Duration::from_secs(599);
    let before = EXPIRY.checked_sub(TICK).expect("positive deadline");
    for client in CLIENTS {
        for (arrival, expected) in [
            (
                sent.checked_sub(TICK).expect("positive send time"),
                Delivery::Discard,
            ),
            (sent, Delivery::Review),
            (before, Delivery::Review),
            (EXPIRY, Delivery::Discard),
            (EXPIRY + TICK, Delivery::Discard),
            (Duration::MAX, Delivery::Discard),
        ] {
            let mut queue = CallbackQueue::new(client);
            let mut polls = queue.open();
            let request = start_and_poll(&mut polls, sent);
            assert!(!polls.send(&request, sent));
            assert!(polls.user_start().is_none());
            assert_eq!(
                polls.receive(&request, arrival, ISSUED),
                expected,
                "{client:?} at {arrival:?}"
            );
            assert_eq!(polls.receive(&request, sent, ISSUED), Delivery::Discard);
        }
        let mut queue = CallbackQueue::new(client);
        let mut polls = queue.open();
        for sent in [EXPIRY, Duration::MAX] {
            let ticket = polls.user_start().expect("new challenge");
            assert!(!polls.send(&ticket, sent));
            assert!(!polls.send(&ticket, FIRST_POLL));
        }
    }
}

#[test]
fn only_a_current_success_reaches_the_body_reader() {
    let invalid = ISSUED.replace("300", "3e2");
    for client in CLIENTS {
        let mut queue = CallbackQueue::new(client);
        let mut polls = queue.open();
        let old = start_and_poll(&mut polls, FIRST_POLL);
        polls.cancel(&old);
        let current = start_and_poll(&mut polls, FIRST_POLL);
        assert_eq!(polls.receive(&old, FIRST_POLL, &invalid), Delivery::Discard);
        assert_eq!(
            polls.receive(&current, FIRST_POLL, &invalid),
            Delivery::Invalid
        );
        assert_eq!(
            polls.receive(&current, FIRST_POLL, ISSUED),
            Delivery::Discard
        );
        let late = start_and_poll(&mut polls, FIRST_POLL);
        assert_eq!(polls.receive(&late, EXPIRY, &invalid), Delivery::Discard);
    }
}

#[test]
fn rebuilding_the_view_does_not_restart_the_callback_sequence() {
    for client in CLIENTS {
        let mut queue = CallbackQueue::new(client);
        let old = start_and_poll(&mut queue.open(), FIRST_POLL);
        let mut replacement = queue.open();
        let fresh = start_and_poll(&mut replacement, FIRST_POLL);
        replacement.cancel(&old);
        replacement.expire(&old, EXPIRY);
        assert_eq!(
            replacement.receive(&old, FIRST_POLL, ISSUED),
            Delivery::Discard
        );
        assert_eq!(
            replacement.receive(&fresh, FIRST_POLL, ISSUED),
            Delivery::Review
        );
    }
}

#[test]
fn silent_expiry_closes_only_the_matching_attempt() {
    for client in CLIENTS {
        let mut queue = CallbackQueue::new(client);
        let mut polls = queue.open();
        let silent = start_and_poll(&mut polls, FIRST_POLL);
        polls.expire(
            &silent,
            EXPIRY.checked_sub(TICK).expect("positive deadline"),
        );
        assert!(polls.user_start().is_none());
        polls.expire(&silent, EXPIRY);
        let fresh = start_and_poll(&mut polls, FIRST_POLL);
        polls.expire(&silent, EXPIRY);
        assert_eq!(polls.receive(&silent, EXPIRY, ISSUED), Delivery::Discard);
        assert_eq!(polls.receive(&fresh, FIRST_POLL, ISSUED), Delivery::Review);
    }
}

#[test]
fn exhausting_the_request_sequence_cannot_reuse_a_ticket() {
    let mut queue = CallbackQueue::new(Client::Desktop);
    let mut polls = queue.open();
    polls.current.sequence = u64::MAX - 1;
    let last = start_and_poll(&mut polls, FIRST_POLL);
    polls.cancel(&last);
    assert!(polls.user_start().is_none());
    assert_eq!(polls.receive(&last, FIRST_POLL, ISSUED), Delivery::Discard);
}
