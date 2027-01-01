# Upload progress replies in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the comparison](comparison-setup.md#run) · [Final receipts](raw-uploads.md) · [Refusal bodies](raw-inventory.md)

## Scope

Check the decoded position and completion fields together with the
status and original body bytes. The caller has already checked the
single outstanding request, current grant, upload location, declared
length and category limits, accepted limit fields, cache policy, device
proof, required nonce and the problem media type for 409. Assume the original bytes are available and no write
is in flight during a position query. Preserve missing and repeated
fields in the input slices. These cases cover the header combinations
in the [three operation responses](openapi.json). Other combinations
are unsupported in this trial. They cannot trigger an action.

| Response | Check | Result |
|---|---|---|
| HEAD 204 | Exactly one position between zero and the declared length | Report the prefix, including a full prefix |
| PATCH 204 | Non-final piece, one false flag, optional position equal to start plus piece length | Pending at the end of the piece |
| PATCH 409 | One false flag, one in-range position different from the requested start and a matching offset problem | Reconcile before another send |
| DELETE 204 | No progress fields | Report cancellation |

Require zero body bytes for every 204. A last request represents all
remaining bytes. No result confirms storage or starts a retry.
A separate [receipt check](raw-uploads.md) handles 201. Parsing HTTP,
checking signatures and deciding whether to reuse an upload resource
after a partial creation remain outside this check.

On 24 December 2026 a temporary negative test confirmed that the
body reader alone accepts an offset problem without any header evidence.
Keep that reader scoped to the body. The eight checks below exercise
the additional conditions before reporting progress. Checked against
[resumable upload draft 16 §§7–9](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-7)
and [RFC 9110 §15.3.5](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.3.5)
on the same day.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Correlate decoded progress fields and problem bytes with one authorised upload request.

use std::io;

use super::Operation;

const MAX_APPEND: u64 = 1 << 20;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Bytes(u64);

#[derive(Clone, Copy)]
enum Request {
    Head,
    More { start: Bytes, sent: Bytes },
    Last { start: Bytes },
    Cancel,
}

#[derive(Clone, Copy)]
struct Reply<'a> {
    status: u16,
    offsets: &'a [Bytes],
    complete: &'a [bool],
    body: &'a [u8],
}

#[derive(Debug, Eq, PartialEq)]
enum Progress {
    Position(Bytes),
    Pending(Bytes),
    Reconcile(Bytes),
    Cancelled,
}

impl Reply<'_> {
    fn review(self, request: Request, length: Bytes) -> Option<Progress> {
        if length.0 == 0 || (self.status == 204 && !self.body.is_empty()) {
            return None;
        }
        let offset = match self.offsets {
            [] => None,
            &[value] if value.0 <= length.0 => Some(value),
            _ => return None,
        };
        match request {
            Request::Head if self.status == 204 && self.complete.is_empty() => {
                offset.map(Progress::Position)
            }
            Request::Cancel
                if self.status == 204 && self.complete.is_empty() && offset.is_none() =>
            {
                Some(Progress::Cancelled)
            }
            Request::More { start, sent } if sent.0 <= MAX_APPEND => {
                let end = Bytes(start.0.checked_add(sent.0)?);
                if end.0 > length.0 {
                    return None;
                }
                if self.status == 204 && self.complete == [false] && offset.is_none_or(|v| v == end)
                {
                    return Some(Progress::Pending(end));
                }
                self.mismatch(start, offset?)
            }
            Request::Last { start } if length.0.checked_sub(start.0)? <= MAX_APPEND => {
                self.mismatch(start, offset?)
            }
            Request::Head | Request::More { .. } | Request::Last { .. } | Request::Cancel => None,
        }
    }

    fn mismatch(self, start: Bytes, current: Bytes) -> Option<Progress> {
        if self.status != 409 || self.complete != [false] || current == start {
            return None;
        }
        super::check(Operation::Append, self.status, self.body).ok()?;
        Some(Progress::Reconcile(current))
    }
}

const LENGTH: Bytes = Bytes(8);
const MORE: Request = Request::More {
    start: Bytes(1),
    sent: Bytes(3),
};
const LAST: Request = Request::Last { start: Bytes(1) };
const EMPTY: Reply<'static> = Reply {
    status: 204,
    offsets: &[],
    complete: &[],
    body: b"",
};
const PARTIAL: Reply<'static> = Reply {
    complete: &[false],
    ..EMPTY
};
const CONFLICT: Reply<'static> = Reply {
    status: 409,
    body: br#"{"type":"urn:spurwerk:depot:offset","status":409,"title":"Test"}"#,
    ..PARTIAL
};

#[test]
fn authorised_prefixes() -> io::Result<()> {
    use std::fmt::Write as _;
    use std::io::Write as _;

    let mut trace = String::new();
    for prefix in 0..=LENGTH.0 {
        let start = Bytes(u64::from(prefix == 0));
        let offsets = &[Bytes(prefix)];
        let head = Reply { offsets, ..EMPTY };
        let observed = head.review(Request::Head, LENGTH);
        let Some(Progress::Position(Bytes(position))) = observed else {
            panic!("missing position at {prefix}");
        };
        assert_eq!(position, prefix);
        write!(trace, "P{position}").expect("trace");
        for request in [
            Request::More {
                start,
                sent: Bytes(1),
            },
            Request::Last { start },
        ] {
            let mismatch = Reply {
                offsets,
                ..CONFLICT
            }
            .review(request, LENGTH);
            let Some(Progress::Reconcile(Bytes(current))) = mismatch else {
                panic!("missing mismatch at {prefix}");
            };
            assert_eq!(current, prefix);
            write!(trace, "M{current}").expect("trace");
        }
    }
    writeln!(io::stdout().lock(), "progress-v1 {trace}")
}

#[test]
fn only_head_can_report_a_position_without_a_completion_flag() {
    for offsets in [&[][..], &[Bytes(9)], &[Bytes(0), Bytes(0)]] {
        assert_eq!(
            Reply { offsets, ..EMPTY }.review(Request::Head, LENGTH),
            None
        );
    }
    let head = Reply {
        offsets: &[Bytes(4)],
        ..EMPTY
    };
    assert_eq!(head.review(Request::Cancel, LENGTH), None);
    assert_eq!(head.review(MORE, LENGTH), None);
    assert_eq!(
        Reply {
            status: 200,
            ..head
        }
        .review(Request::Head, LENGTH),
        None
    );
    assert_eq!(
        EMPTY.review(Request::Cancel, LENGTH),
        Some(Progress::Cancelled)
    );
    assert_eq!(PARTIAL.review(Request::Cancel, LENGTH), None);
    assert_eq!(
        Reply {
            status: 201,
            ..EMPTY
        }
        .review(Request::Cancel, LENGTH),
        None
    );
}

#[test]
fn a_partial_acknowledgement_covers_the_exact_piece() {
    let all = Request::More {
        start: Bytes(0),
        sent: LENGTH,
    };
    let finish = Request::Last { start: LENGTH };
    let ack = Reply {
        offsets: &[LENGTH],
        ..PARTIAL
    };
    assert_eq!(ack.review(all, LENGTH), Some(Progress::Pending(LENGTH)));
    assert_eq!(ack.review(finish, LENGTH), None);
    let earlier = Reply {
        offsets: &[Bytes(4)],
        ..CONFLICT
    };
    assert_eq!(
        earlier.review(finish, LENGTH),
        Some(Progress::Reconcile(Bytes(4)))
    );
    for offsets in [&[][..], &[Bytes(4)]] {
        let ack = Reply { offsets, ..PARTIAL };
        assert_eq!(ack.review(MORE, LENGTH), Some(Progress::Pending(Bytes(4))));
        assert_eq!(ack.review(LAST, LENGTH), None);
        assert_eq!(ack.review(Request::Head, LENGTH), None);
        assert_eq!(Reply { status: 201, ..ack }.review(MORE, LENGTH), None);
    }
    for offsets in [&[Bytes(3)][..], &[Bytes(5)], &[Bytes(4), Bytes(4)]] {
        assert_eq!(Reply { offsets, ..PARTIAL }.review(MORE, LENGTH), None);
    }
}

#[test]
fn no_content_means_zero_bytes() {
    for (request, reply) in [
        (
            Request::Head,
            Reply {
                offsets: &[Bytes(1)],
                ..EMPTY
            },
        ),
        (Request::Cancel, EMPTY),
        (MORE, PARTIAL),
    ] {
        assert_eq!(
            Reply {
                body: b" ",
                ..reply
            }
            .review(request, LENGTH),
            None
        );
    }
}

#[test]
fn mismatches_require_one_different_in_range_position() {
    for offsets in [&[][..], &[Bytes(1)], &[Bytes(9)], &[Bytes(3), Bytes(3)]] {
        for request in [MORE, LAST] {
            assert_eq!(
                Reply {
                    offsets,
                    ..CONFLICT
                }
                .review(request, LENGTH),
                None
            );
        }
    }
}

#[test]
fn no_completion_or_duplicate_flag_can_advance_a_partial_transfer() {
    for complete in [&[][..], &[true], &[false, false], &[false, true]] {
        let mismatch = Reply {
            offsets: &[Bytes(4)],
            complete,
            ..CONFLICT
        };
        for request in [MORE, LAST] {
            assert_eq!(mismatch.review(request, LENGTH), None);
        }
        assert_eq!(
            Reply {
                complete,
                ..PARTIAL
            }
            .review(MORE, LENGTH),
            None
        );
    }
}

#[test]
fn only_the_offset_problem_explains_a_position_mismatch() {
    let mismatch = Reply {
        offsets: &[Bytes(4)],
        ..CONFLICT
    };
    let expired = super::problem_bytes("urn:spurwerk:depot:expired", 410);
    let other = super::problem_bytes("urn:spurwerk:depot:conflict", 409);
    for request in [MORE, LAST] {
        for body in [&[][..], &other, super::AUTH.as_bytes()] {
            assert_eq!(Reply { body, ..mismatch }.review(request, LENGTH), None);
        }
        for (status, body) in [
            (400, CONFLICT.body),
            (401, super::AUTH.as_bytes()),
            (410, &expired),
        ] {
            let failure = Reply {
                status,
                body,
                ..mismatch
            };
            assert_eq!(failure.review(request, LENGTH), None);
        }
    }
}

#[test]
fn checked_arithmetic_bounds_the_outstanding_piece() {
    let length = Bytes(MAX_APPEND + 1);
    let at_limit = Request::More {
        start: Bytes(0),
        sent: Bytes(MAX_APPEND),
    };
    assert_eq!(
        PARTIAL.review(at_limit, length),
        Some(Progress::Pending(Bytes(MAX_APPEND)))
    );
    for (start, sent) in [(0, MAX_APPEND + 1), (2, MAX_APPEND), (u64::MAX, 1)] {
        let request = Request::More {
            start: Bytes(start),
            sent: Bytes(sent),
        };
        assert_eq!(PARTIAL.review(request, length), None);
    }
    let mismatch = Reply {
        offsets: &[Bytes(2)],
        ..CONFLICT
    };
    assert_eq!(
        mismatch.review(LAST, length),
        Some(Progress::Reconcile(Bytes(2)))
    );
    for start in [Bytes(0), Bytes(MAX_APPEND + 2)] {
        assert_eq!(mismatch.review(Request::Last { start }, length), None);
    }
    assert_eq!(EMPTY.review(Request::Cancel, Bytes(0)), None);
}
```

## Joint comparison

For each of the nine prefixes of the [eight-byte document](../0.1.0-draft.2/upload-comparison.md#expected-decisions),
take the first position and both stale append results from Depot.
Check the full row shape before selecting these 27 observations. The
inherited model separately compares both clients with the entire trace,
including six denials, the repeat query and expiry in each row.

Check the authorised creation replay separately at creation, one
nanosecond later, after an hour, one second before expiry, one
nanosecond before expiry and at expiry. Zero whole seconds still
identifies a pending resource. A lookup crossing the deadline must
report expiry even if it started while the resource was available.

```powershell
$positions = [Text.StringBuilder]::new()
$rows = [regex]::Matches($uploadTrace, '(P[0-8]M[0-8]M[0-8])DDDDDDP[0-8]E')
if ($rows.Count -ne 9 -or ![string]::Equals(($rows.Value -join ''), $uploadTrace, [StringComparison]::Ordinal)) {
    throw 'Incomplete Depot upload trace'
}
foreach ($row in $rows) {
    $null = $positions.Append($row.Groups[1].Value)
}
Assert-WireReport 'refusal::progress::authorised_prefixes' 'progress-v1 ' $positions.ToString()
'Matched 27 upload positions and conflicts against Depot.'
$expiryCase = 'replay::creation_lifetime_is_measured_after_lookup'
$expiryArgs = @('-p', 'spwk-depot-media-study')
$remaining = Get-DepotTrace $depot upload $expiryCase 'upload-lifetime-v1 ' $expiryArgs
if (![string]::Equals($remaining, '86400,86399,82800,1,0,expired', [StringComparison]::Ordinal)) {
    throw 'Unexpected remaining upload lifetime'
}
'Matched the six remaining upload lifetime observations against Depot.'
```
