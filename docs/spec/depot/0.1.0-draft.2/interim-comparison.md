# Interim upload progress in both clients

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Conformance](checks.md) · [Offset recovery](upload-comparison.md)

## Comparison

For each initial prefix of an eight-byte document, interrupt the next
append at every possible position from that prefix to the end. Include
an empty append and an empty final piece. Each client model compares
all 45 five-event sequences with the
[Depot trial at `23096df`](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/23096df0fbfe501b7bc1fb8f88b497d924ea94da2485cf97467949c2b02cc4c3/docs/i0-trust.md#comparing-progress-with-both-clients).

For example, `C2A5P5A8V` announces two bytes on creation, shows
five during the interrupted append and confirms five through a
separate position query. The resumed append shows eight. Only the
final verified reply can complete the transfer. Losing that reply
leaves the outcome unconfirmed, even when the display shows eight.

- The interop value is 11. Ignore a missing or different version before
  using any other field. Reject a changed creation address or an address
  in an append notice. Creation can omit its position.
- An observation belongs to one binding, generation, operation and
  request attempt. After interruption, discard the display position
  and use the [recovery decision](upload-comparison.md#expected-decisions).
  A delayed observation or final reply from the old attempt has no effect.
- The trial uses decoded events. An instance stands for a confirmed
  origin, and the synthetic file bytes stand for an independently
  checked final result. Both contexts use the same Rust logic with
  distinct installations and grants. They exercise no HTTP stack,
  URL parser, digest implementation, disk storage or D7 connection.
  The [header checks](wire-check/README.md#response-headers) cover
  the OpenAPI declarations separately.

## Reproduction

Follow [upload recovery](upload-comparison.md#reproduction) in a
fresh temporary package through creation of `upload.bin`. Keep the
same PowerShell session, variables and two comparison functions.
Run this additional block with the same offline Cargo settings.

```powershell
$case = 'interim::an_interrupted_append_reports_only_the_accepted_prefix'
$sample = Get-DepotTrace $depot upload $case 'upload-interim-v1 ' @('-p','spwk-depot-media-study')
$expected = '11:'
foreach ($first in 0..8) {
    foreach ($stop in $first..8) {
        $expected += 'C{0}A{1}P{1}A8V' -f $first,$stop
    }
}
Write-DepotSample 'interim.bin' $sample $expected
```

Create `tests/save/upload/` and append these lines to `tests/save/upload.rs`.

```rust
#[path = "upload/interim.rs"]
mod interim;
```

Save the following two modules in that directory. Run the
[four package checks](authorisation-trial.md#reproduction) under
the isolated Rust 1.100.1 exception.

On 22 December 2026, Windows x86-64 passed six authorisation and
sixteen save tests including the six interim checks. Both contexts
matched all 408 bytes. Formatting, Clippy and rustdoc passed. Ten
temporary changes failed the targeted tests. They weakened the
version, origin, inventory, resource, required append position,
lower and upper position bounds, two attempt checks or final byte
comparison. The unchanged modules passed again.

## Request model and comparison

Save as `interim.rs`.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Interim observations for one decoded upload request.

use core::fmt::{self, Write as _};

use super::super::{Binding, Generation, Instance, Inventory, Operation};
use super::{Access, DOCUMENT, Decision, HEADLESS, OWNER, Offset, Reply, Request};

const SAMPLE: &[u8] = include_bytes!("../../../interim.bin");
const VERSION: Version = Version(11);
const END: Offset = Offset(DOCUMENT.len());

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Version(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Attempt(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Resource(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Ticket {
    owner: Binding,
    generation: Generation,
    operation: Operation,
    attempt: Attempt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Location {
    origin: Instance,
    inventory: Inventory,
    resource: Resource,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Target {
    Create(Option<Location>),
    Append(Location),
}

#[derive(Clone, Copy)]
struct Notice {
    version: Option<Version>,
    location: Option<Location>,
    offset: Option<Offset>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Watch {
    active: Option<Ticket>,
    target: Target,
    shown: Offset,
    sent: Offset,
}

#[derive(Debug, Eq, PartialEq)]
enum Outcome {
    Ignore,
    Stop,
    Show(Offset),
}

#[derive(Clone, Copy)]
enum Final<'a> {
    Verified(&'a [u8]),
    Refused,
}

#[derive(Debug, Eq, PartialEq)]
enum Completion {
    Ignore,
    Stop,
    Stored,
}

impl Watch {
    fn finish(&mut self, ticket: Ticket, access: Access, reply: Final<'_>) -> Completion {
        if self.active != Some(ticket) {
            return Completion::Ignore;
        }
        self.active = None;
        match reply {
            Final::Verified(bytes)
                if matches!(access, Access::Current(active) if active == ticket.owner)
                    && self.sent == END
                    && bytes == DOCUMENT =>
            {
                Completion::Stored
            }
            Final::Verified(_) | Final::Refused => Completion::Stop,
        }
    }

    fn observe(&mut self, ticket: Ticket, access: Access, notice: Notice) -> Outcome {
        if self.active != Some(ticket) || notice.version != Some(VERSION) {
            return Outcome::Ignore;
        }
        let offset = notice.offset.unwrap_or(self.shown);
        if !matches!(access, Access::Current(active) if active == ticket.owner)
            || offset.0 < self.shown.0
            || offset.0 > self.sent.0
            || offset.0 > END.0
        {
            return self.stop();
        }
        match (self.target, notice.location) {
            (Target::Create(previous), Some(place))
                if place.origin == ticket.owner.instance
                    && place.inventory == ticket.owner.inventory
                    && previous.is_none_or(|old| old == place) =>
            {
                self.target = Target::Create(Some(place));
            }
            (Target::Append(_), None) if notice.offset.is_some() => {}
            (Target::Create(_) | Target::Append(_), _) => return self.stop(),
        }
        self.shown = offset;
        Outcome::Show(offset)
    }

    fn stop(&mut self) -> Outcome {
        self.active = None;
        Outcome::Stop
    }
}

fn first(owner: Binding) -> Ticket {
    Ticket {
        owner,
        generation: Generation(1),
        operation: Operation(2),
        attempt: Attempt(1),
    }
}

fn create(ticket: Ticket) -> Watch {
    Watch {
        active: Some(ticket),
        target: Target::Create(None),
        shown: Offset(0),
        sent: END,
    }
}

fn announcement(owner: Binding) -> Notice {
    Notice {
        version: Some(VERSION),
        location: Some(Location {
            origin: owner.instance,
            inventory: owner.inventory,
            resource: Resource(42),
        }),
        offset: Some(END),
    }
}

fn progress(at: Offset) -> Notice {
    Notice {
        version: Some(VERSION),
        location: None,
        offset: Some(at),
    }
}

fn append(ticket: Ticket, location: Location, confirmed: Offset, sent: Offset) -> Watch {
    Watch {
        active: Some(ticket),
        target: Target::Append(location),
        shown: confirmed,
        sent,
    }
}

fn record_notice(
    out: &mut String,
    watch: &mut Watch,
    current: Ticket,
    notice: Notice,
) -> fmt::Result {
    let Outcome::Show(Offset(at)) = watch.observe(current, Access::Current(current.owner), notice)
    else {
        return Err(fmt::Error);
    };
    let kind = match watch.target {
        Target::Create(Some(_)) => 'C',
        Target::Append(_) => 'A',
        Target::Create(None) => return Err(fmt::Error),
    };
    write!(out, "{kind}{at}")
}

fn compare(out: &mut String, owner: Binding, start: Offset, stop: Offset) -> fmt::Result {
    let ticket = first(owner);
    let mut creation = create(ticket);
    creation.sent = start;
    record_notice(
        out,
        &mut creation,
        ticket,
        Notice {
            offset: Some(start),
            ..announcement(owner)
        },
    )?;
    let Target::Create(Some(place)) = creation.target else {
        return Err(fmt::Error);
    };
    creation.stop();

    let writing = Ticket {
        attempt: Attempt(2),
        ..ticket
    };
    let mut piece = append(writing, place, start, stop);
    record_notice(out, &mut piece, writing, progress(stop))?;
    piece.stop();

    let decision = super::review(
        END,
        owner,
        Access::Current(owner),
        Request::Head,
        Reply::Position(Some(stop)),
    );
    let Decision::Resume(confirmed) = decision else {
        return Err(fmt::Error);
    };
    super::record(out, decision)?;
    let retry = Ticket {
        attempt: Attempt(3),
        ..ticket
    };
    let mut last = append(retry, place, confirmed, END);
    assert_eq!(
        last.observe(writing, Access::Current(owner), progress(END)),
        Outcome::Ignore
    );
    assert_eq!(last.shown, confirmed);
    record_notice(out, &mut last, retry, progress(END))?;
    assert_eq!(last.active, Some(retry));
    assert_eq!(
        last.finish(writing, Access::Current(owner), Final::Verified(DOCUMENT)),
        Completion::Ignore
    );
    assert_eq!(
        last.finish(retry, Access::Current(owner), Final::Verified(DOCUMENT)),
        Completion::Stored
    );
    assert_eq!(
        last.finish(retry, Access::Current(owner), Final::Verified(DOCUMENT)),
        Completion::Ignore
    );
    out.push('V');
    Ok(())
}

#[test]
fn both_clients_match_all_prefix_and_interruption_pairs() -> fmt::Result {
    for owner in [OWNER, HEADLESS] {
        let mut out = format!("{}:", VERSION.0);
        for start in 0..=DOCUMENT.len() {
            for stop in start..=DOCUMENT.len() {
                compare(&mut out, owner, Offset(start), Offset(stop))?;
            }
        }
        assert_eq!(out.as_bytes(), SAMPLE);
    }
    Ok(())
}

#[path = "rejections.rs"]
mod rejections;
```

## Rejected and ignored replies

Save as `rejections.rs`.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Refused and ignored callbacks in both client contexts.

use core::fmt;

use super::super::super::Grant;
use super::{
    Access, Attempt, Binding, Completion, DOCUMENT, END, Final, Generation, HEADLESS, Instance,
    Inventory, Location, Notice, OWNER, Offset, Operation, Outcome, Resource, Target, Ticket,
    Version, announcement, append, create, first, progress,
};

#[test]
fn wrong_version_or_old_request_cannot_redirect_or_advance() {
    for owner in [OWNER, HEADLESS] {
        let ticket = first(owner);
        let mut watch = create(ticket);
        let access = Access::Current(owner);
        let message = announcement(owner);
        let initial = watch;
        for version in [None, Some(Version(16))] {
            for location in [None, message.location] {
                assert_eq!(
                    watch.observe(
                        ticket,
                        access,
                        Notice {
                            version,
                            location,
                            ..message
                        }
                    ),
                    Outcome::Ignore
                );
                assert_eq!(watch, initial);
            }
        }
        for stale in [
            Ticket {
                attempt: Attempt(0),
                ..ticket
            },
            Ticket {
                operation: Operation(0),
                ..ticket
            },
            Ticket {
                generation: Generation(0),
                ..ticket
            },
            Ticket {
                owner: Binding {
                    grant: Grant(99),
                    ..owner
                },
                ..ticket
            },
        ] {
            assert_eq!(watch.observe(stale, access, message), Outcome::Ignore);
            assert_eq!(watch, initial);
        }
    }
}

#[test]
fn announcement_stays_with_one_resource() -> fmt::Result {
    for owner in [OWNER, HEADLESS] {
        let ticket = first(owner);
        let access = Access::Current(owner);
        let mut watch = create(ticket);
        let message = announcement(owner);
        let place = message.location.ok_or(fmt::Error)?;
        let early = Notice {
            offset: None,
            ..message
        };
        assert_eq!(
            watch.observe(ticket, access, early),
            Outcome::Show(Offset(0))
        );
        assert_eq!(watch.target, Target::Create(Some(place)));
        assert_eq!(watch.observe(ticket, access, message), Outcome::Show(END));
        assert_eq!(watch.observe(ticket, access, early), Outcome::Show(END));
        for location in [
            None,
            Some(Location {
                origin: Instance(77),
                ..place
            }),
            Some(Location {
                inventory: Inventory(77),
                ..place
            }),
            Some(Location {
                resource: Resource(77),
                ..place
            }),
        ] {
            let mut invalid = watch;
            assert_eq!(
                invalid.observe(
                    ticket,
                    access,
                    Notice {
                        location,
                        ..message
                    }
                ),
                Outcome::Stop
            );
            assert_eq!(invalid.target, watch.target);
            assert_eq!(invalid.observe(ticket, access, message), Outcome::Ignore);
            if location.is_none_or(|l| l.resource == place.resource) {
                assert_eq!(
                    create(ticket).observe(
                        ticket,
                        access,
                        Notice {
                            location,
                            ..message
                        }
                    ),
                    Outcome::Stop
                );
            }
        }
    }
    Ok(())
}

#[test]
fn no_information_after_access_loss_or_cancellation() {
    for (owner, other) in [(OWNER, HEADLESS), (HEADLESS, OWNER)] {
        let ticket = first(owner);
        let message = announcement(owner);
        for access in [
            Access::MemberLost,
            Access::PairingLost,
            Access::Current(other),
        ] {
            let mut watch = create(ticket);
            assert_eq!(watch.observe(ticket, access, message), Outcome::Stop);
            assert_eq!(watch.target, Target::Create(None));
            assert_eq!(watch.shown, Offset(0));
            assert_eq!(
                watch.observe(ticket, Access::Current(owner), message),
                Outcome::Ignore
            );
        }
        let mut cancelled = create(ticket);
        cancelled.stop();
        assert_eq!(
            cancelled.observe(ticket, Access::Current(owner), message),
            Outcome::Ignore
        );
    }
}

#[test]
fn append_requires_bounded_absolute_progress_without_a_location() -> fmt::Result {
    for owner in [OWNER, HEADLESS] {
        let ticket = first(owner);
        let access = Access::Current(owner);
        let message = announcement(owner);
        let place = message.location.ok_or(fmt::Error)?;
        let mut watch = append(ticket, place, Offset(2), Offset(6));
        let next = progress(Offset(4));
        for _ in 0..2 {
            assert_eq!(
                watch.observe(ticket, access, next),
                Outcome::Show(Offset(4))
            );
        }
        for bad in [
            Notice {
                location: Some(place),
                ..next
            },
            Notice {
                offset: None,
                ..next
            },
            progress(Offset(3)),
            progress(Offset(7)),
        ] {
            let mut invalid = watch;
            assert_eq!(invalid.observe(ticket, access, bad), Outcome::Stop);
            assert_eq!(invalid.shown, watch.shown);
        }
        let mut too_long = append(ticket, place, END, Offset(9));
        assert_eq!(
            too_long.observe(ticket, access, progress(Offset(9))),
            Outcome::Stop
        );
    }
    Ok(())
}

#[test]
fn full_progress_still_requires_a_matching_final_result() -> fmt::Result {
    for owner in [OWNER, HEADLESS] {
        let ticket = first(owner);
        let access = Access::Current(owner);
        let place = announcement(owner).location.ok_or(fmt::Error)?;
        for (current, reply) in [
            (access, Final::Refused),
            (access, Final::Verified(b"abcdefgX")),
            (Access::PairingLost, Final::Verified(DOCUMENT)),
        ] {
            let mut last = append(ticket, place, Offset(4), END);
            assert_eq!(
                last.observe(ticket, access, progress(END)),
                Outcome::Show(END)
            );
            assert_eq!(last.finish(ticket, current, reply), Completion::Stop);
            assert_eq!(
                last.finish(ticket, access, Final::Verified(DOCUMENT)),
                Completion::Ignore
            );
        }
        let mut partial = append(ticket, place, Offset(0), Offset(3));
        assert_eq!(
            partial.finish(ticket, access, Final::Verified(DOCUMENT)),
            Completion::Stop
        );
    }
    Ok(())
}
```
