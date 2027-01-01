# Interrupted download checks in draft.3

> **Doc type:** Living spec — isolated joint comparison. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Field checks](download-fields.md) · [Preparation](comparison-setup.md) · [Joint comparison](comparison-suite.md)

## Inputs

Use the [same 13 Depot bodies](../0.1.0-draft.2/comparison-checks.md#receipt-bodies)
as the original four recovery tests. The seven additional cases supply
synthetic field values. Use the same checks for both builds. A short
bounded response can advance a private prefix. A second request after
loss of the grant must fail. Changing one byte of the first piece must
prevent completion, even when the final piece matches. A complete
replacement can still succeed.

The fixed file is `abcdef`. The negative digest example is the SHA-256
of `cdef` alone. The older eight-byte version and the same-length
replacement case exercise separate restarts with a previous tag. The
shorter bounded responses are local variations. Depot supplies only
the six open-ended suffixes and seven whole replacements.

## Regression checks

On 24 December 2026 on Windows x86-64 all eleven receipt tests
passed. In a separate temporary copy remove the version comparison
on a bounded 206 or accept any non-empty intermediate piece. Neither
change may survive. The tests reject both changes and 18 other
alterations to range parsing, tag and digest checks, access or
assembly. Restore the two modules and repeat the original tests.

## Cases

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match the contract field values to a single interrupted synthetic receipt.

use super::ranges::{self, CURRENT_TAG, OLD_TAG, Request};
use super::{Bytes, Grant, Prefix, Refusal, Reply, Segment};

const DIGEST: &str = include_str!("../../digest.txt");

#[derive(Clone, Copy)]
struct Response<'a> {
    status: u16,
    tag: &'a [&'a str],
    digest: &'a [&'a str],
    accept: &'a [&'a str],
    range: &'a [&'a str],
    body: &'a [u8],
}

#[derive(Debug, Eq, PartialEq)]
enum Progress {
    More(Vec<u8>),
    Complete(Vec<u8>),
}

fn resume(
    grant: Grant,
    saved: Prefix<'_>,
    request: Request<'_>,
    response: Response<'_>,
) -> Result<Progress, Refusal> {
    if matches!(grant, Grant::Lost) {
        return Err(Refusal::Denied);
    }
    let end = ranges::requested_end(saved, request).ok_or(Refusal::Inconsistent)?;
    if response.tag != [CURRENT_TAG] || response.digest != [DIGEST] {
        return Err(Refusal::Inconsistent);
    }
    let reply = match response.status {
        200 if response.range.is_empty() && response.accept == ["bytes"] => {
            Reply::Whole(super::HEAD, response.body)
        }
        206 if (response.accept.is_empty() || response.accept == ["bytes"])
            && saved.meta == super::HEAD
            && ranges::matches_interval(response.range, saved.bytes.len(), end) =>
        {
            let first = saved.bytes.len();
            if end + 1 - first != response.body.len() {
                return Err(Refusal::Inconsistent);
            }
            if end + 1 < super::HEAD.length.0 {
                return Ok(Progress::More([saved.bytes, response.body].concat()));
            }
            let segment = Segment {
                first: Bytes(first),
                last: Bytes(end),
            };
            Reply::Partial(segment, super::HEAD, response.body)
        }
        _ => return Err(Refusal::Inconsistent),
    };
    super::recover(grant, saved, reply, super::known_fixture).map(Progress::Complete)
}

const REQUEST: Request<'static> = Request {
    range: &["bytes=2-"],
    if_range: &[CURRENT_TAG],
};

const PARTIAL: Response<'static> = Response {
    status: 206,
    tag: &[CURRENT_TAG],
    digest: &[DIGEST],
    accept: &[],
    range: &["bytes 2-5/6"],
    body: b"cdef",
};

const WHOLE: Response<'static> = Response {
    status: 200,
    accept: &["bytes"],
    range: &[],
    body: super::CURRENT,
    ..PARTIAL
};

fn finish(saved: Prefix<'_>, request: Request<'_>, response: Response<'_>) {
    assert_eq!(
        resume(Grant::Current, saved, request, response),
        Ok(Progress::Complete(super::CURRENT.to_vec()))
    );
}

#[test]
fn check_every_depot_suffix_and_replacement() -> Result<(), Refusal> {
    let mut bodies = super::RESPONSES.as_slice();
    let size = super::CURRENT.len();
    for first in 0..size {
        let (body, rest) = bodies
            .split_at_checked(size - first)
            .ok_or(Refusal::Inconsistent)?;
        let saved = Prefix {
            bytes: super::CURRENT.get(..first).ok_or(Refusal::Inconsistent)?,
            ..super::prefix()
        };
        let request = Request {
            range: &[&format!("bytes={first}-")],
            ..REQUEST
        };
        let reply = Response {
            range: &[&format!("bytes {first}-5/6")],
            body,
            ..PARTIAL
        };
        finish(saved, request, reply);
        bodies = rest;
    }
    for first in 1..super::OLD.len() {
        let (body, rest) = bodies.split_at_checked(size).ok_or(Refusal::Inconsistent)?;
        let saved = Prefix {
            meta: super::Metadata {
                tag: super::Tag(1),
                digest: super::Digest(1),
                length: Bytes(super::OLD.len()),
            },
            bytes: super::OLD.get(..first).ok_or(Refusal::Inconsistent)?,
        };
        let request = Request {
            range: &[&format!("bytes={first}-")],
            if_range: &[OLD_TAG],
        };
        let reply = Response { body, ..WHOLE };
        finish(saved, request, reply);
        assert!(resume(Grant::Current, saved, request, PARTIAL).is_err());
        bodies = rest;
    }
    assert_eq!(bodies, []);
    Ok(())
}

#[test]
fn reject_the_wrong_whole_file_digest_even_on_a_valid_suffix() {
    let suffix = "sha-256=:lye8OjH1oJmUqECHkaIttLElAkUubl0ApZoO+DQrQc8=:";
    for reply in [PARTIAL, WHOLE] {
        finish(super::prefix(), REQUEST, reply);
        for digest in [
            &[][..],
            &[DIGEST, DIGEST],
            &[suffix],
            &[&format!("{DIGEST}\n")],
        ] {
            let wrong = Response { digest, ..reply };
            assert!(resume(Grant::Current, super::prefix(), REQUEST, wrong).is_err());
        }
        let wrong = Response {
            tag: &["W/\"r2\""],
            ..reply
        };
        assert_eq!(
            resume(Grant::Lost, super::prefix(), REQUEST, wrong),
            Err(Refusal::Denied)
        );
        assert!(resume(Grant::Current, super::prefix(), REQUEST, wrong).is_err());
    }
}

#[test]
fn only_the_requested_bytes_can_extend_the_prefix() -> Result<(), Refusal> {
    for end in 2..=8 {
        let last = end.min(5);
        let request = Request {
            range: &[&format!("bytes=02-{end}")],
            ..REQUEST
        };
        let response = Response {
            range: &[&format!("bytes 2-{last}/6")],
            body: super::CURRENT.get(2..=last).ok_or(Refusal::Inconsistent)?,
            ..PARTIAL
        };
        let progress = resume(Grant::Current, super::prefix(), request, response)?;
        if last == 5 {
            assert_eq!(progress, Progress::Complete(super::CURRENT.to_vec()));
        } else {
            assert_eq!(
                progress,
                Progress::More(
                    super::CURRENT
                        .get(..=last)
                        .ok_or(Refusal::Inconsistent)?
                        .to_vec()
                )
            );
            assert!(resume(Grant::Current, super::prefix(), request, PARTIAL).is_err());
            assert!(resume(Grant::Current, super::prefix(), REQUEST, response).is_err());
        }
    }
    Ok(())
}

#[test]
fn reject_gaps_reversals_duplicates_and_invalid_units() {
    for range in [
        &[][..],
        &["bytes=2-", "bytes=2-"],
        &["bytes=2-1"],
        &["bytes=1-"],
        &["bytes=3-"],
        &["items=2-"],
        &["bytes=+2-"],
        &["bytes=000000002-"],
        &["bytes=2-000000005"],
        &["bytes=2-5,6-7"],
        &["bytes=2-5\n"],
    ] {
        let request = Request { range, ..REQUEST };
        assert!(resume(Grant::Current, super::prefix(), request, PARTIAL).is_err());
    }
    for range in [
        &[][..],
        &["bytes 2-5/6", "bytes 2-5/6"],
        &["bytes 1-5/6"],
        &["bytes 3-5/6"],
        &["bytes 2-4/6"],
        &["bytes 2-6/6"],
        &["bytes 2-5/7"],
        &["bytes 2-5/*"],
        &["items 2-5/6"],
        &["bytes 2-5/000000006"],
        &["bytes 2-5/6\n"],
    ] {
        let reply = Response { range, ..PARTIAL };
        assert!(resume(Grant::Current, super::prefix(), REQUEST, reply).is_err());
    }
}

#[test]
fn do_not_reuse_changed_or_ambiguous_metadata() {
    for invalid in [
        &[][..],
        &[CURRENT_TAG, CURRENT_TAG],
        &[OLD_TAG],
        &["r2"],
        &["\"R2\""],
    ] {
        let request = Request {
            if_range: invalid,
            ..REQUEST
        };
        assert!(resume(Grant::Current, super::prefix(), request, PARTIAL).is_err());
        let reply = Response {
            tag: invalid,
            ..PARTIAL
        };
        assert!(resume(Grant::Current, super::prefix(), REQUEST, reply).is_err());
    }
    for response in [
        Response {
            status: 416,
            ..PARTIAL
        },
        Response {
            accept: &["bytes", "bytes"],
            ..PARTIAL
        },
        Response {
            accept: &["items"],
            ..PARTIAL
        },
        Response {
            range: PARTIAL.range,
            ..WHOLE
        },
        Response {
            accept: &[],
            ..WHOLE
        },
        Response {
            accept: &["items"],
            ..WHOLE
        },
        Response {
            body: b"def",
            ..PARTIAL
        },
        Response {
            body: b"cdee",
            ..PARTIAL
        },
        Response {
            body: b"abcdeg",
            ..WHOLE
        },
        Response {
            body: b"abcde",
            ..WHOLE
        },
    ] {
        assert!(resume(Grant::Current, super::prefix(), REQUEST, response).is_err());
    }
}

#[test]
fn verify_all_bytes_only_when_the_last_piece_arrives() -> Result<(), Refusal> {
    let first = Request {
        range: &["bytes=2-3"],
        ..REQUEST
    };
    let second = Request {
        range: &["bytes=4-"],
        ..REQUEST
    };
    let last = Response {
        range: &["bytes 4-5/6"],
        body: b"ef",
        ..PARTIAL
    };
    for body in [&b"c"[..], b"cde"] {
        let reply = Response {
            range: &["bytes 2-3/6"],
            body,
            ..PARTIAL
        };
        assert_eq!(
            resume(Grant::Current, super::prefix(), first, reply),
            Err(Refusal::Inconsistent)
        );
    }
    for body in [b"cd", b"cx"] {
        let reply = Response {
            range: &["bytes 2-3/6"],
            body,
            ..PARTIAL
        };
        let Progress::More(bytes) = resume(Grant::Current, super::prefix(), first, reply)? else {
            return Err(Refusal::Inconsistent);
        };
        let saved = Prefix {
            bytes: &bytes,
            ..super::prefix()
        };
        assert_eq!(
            resume(Grant::Lost, saved, second, last),
            Err(Refusal::Denied)
        );
        assert!(resume(Grant::Current, saved, first, reply).is_err());
        if body == b"cd" {
            finish(saved, second, last);
        } else {
            assert_eq!(
                resume(Grant::Current, saved, second, last),
                Err(Refusal::Digest)
            );
            finish(saved, second, WHOLE);
        }
    }
    Ok(())
}

#[test]
fn a_new_version_must_replace_even_a_prefix_of_the_same_length() {
    let saved = Prefix {
        meta: super::Metadata {
            tag: super::Tag(1),
            digest: super::Digest(1),
            ..super::HEAD
        },
        bytes: b"AB",
    };
    let request = Request {
        if_range: &[OLD_TAG],
        ..REQUEST
    };
    finish(saved, request, WHOLE);
    assert_eq!(
        resume(Grant::Current, saved, request, PARTIAL),
        Err(Refusal::Inconsistent)
    );
    let bounded = Request {
        range: &["bytes=2-3"],
        ..request
    };
    let piece = Response {
        range: &["bytes 2-3/6"],
        body: b"cd",
        ..PARTIAL
    };
    assert_eq!(
        resume(Grant::Current, saved, bounded, piece),
        Err(Refusal::Inconsistent)
    );
    let invalid = Response {
        tag: &[OLD_TAG],
        ..WHOLE
    };
    assert!(resume(Grant::Current, saved, request, invalid).is_err());
}
```
