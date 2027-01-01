# Recovering a synthetic receipt

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Transfer rules](README.md#file-transfer) · [Conformance](checks.md) · [Joint trial](comparison-checks.md#receipt-bodies)

## Scope

Read the six suffixes and seven replacements from the separate Depot
test. A suffix starts at the retained byte count. A replacement discards
the retained prefix, including one longer than the new representation.
Check access first. Only consider an open-ended range that supplies the
entire remainder. Reject a gap, overlap, altered total, different strong
tag or digest on a partial reply, or a full reply reusing the same strong
tag for different metadata. Never expose a result without checking the
complete representation. Reject empty receipts and sizes above 50 MiB.

The test supplies already decoded metadata, a previously checked local
prefix and current access for a single pairing and inventory. Only the
synthetic response bodies come from Depot. The digest marker represents
an independent whole-file comparison with the known six bytes. The
Rust example performs no cryptography, header parsing, credential handling,
network request, file import or storage of user data. The live client
must also check the origin, media type, content safety, real SHA-256
digest and current grant before storing anything.

On 21 December 2026 the four cases passed on Windows x86-64.
Changing the first byte of each of the 13 bodies in turn caused a
digest refusal. The unmodified input passed again. Checked the
[strong comparison and range rules](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.5)
and [representation digest scope](https://www.rfc-editor.org/rfc/rfc9530.html#section-3)
on the same date. The required headers for each status are in
[the OpenAPI description](openapi.json).

## Whole-file digests after interruption

The [joint run](comparison-suite.md#compare-the-clients) also checks
`recovery-v1` from Depot. Both service tests must agree with the known
suffix and replacement bodies. Use the same retained bytes for the two
three-byte interruptions as for the original requests. In each case
compute SHA-256 independently over the bytes returned by `recover`
and check the whole representation digest, including after a partial reply.

| First body | Retained | Service reply body | Expected complete file |
|---|---:|---|---|
| `abcdef` | 3 | `def` | `abcdef` |
| `ABCDEF` | 3 | `abcdef` | `abcdef` |
| `ABCDEFGH` | 7 | `abcdef` | `abcdef` |

Require all three first bodies and their hashes as well. A match in
length alone cannot authorise appending a suffix. A stale tag takes
precedence even when the saved prefix is longer than the current file.
Checked [RFC 9110 §13.1.5](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.5)
and [RFC 9530 §3](https://www.rfc-editor.org/rfc/rfc9530.html#section-3)
on 23 December 2026. These are fixed ASCII fixtures and decoded replies.

## Reproduction

Use the [isolated Rust 1.100.1 package](authorisation-trial.md#reproduction)
approved for this trial. Put this block in `tests/receipt.rs`. Generate
`responses.bin` with the [joint trial](comparison-checks.md#receipt-bodies)
before building this test. Never place the binary in a repository.
Run the package checks there. The procedure checks the exact length and
bytes before compilation. One test consumes all 13 bodies in order.
The other three exercise refusal and consistency, including an overflowing
inclusive end, revoked access, bad data on either side of the interruption
and an excessive total.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated receipt recovery from decoded responses and fixed synthetic bodies.

#![cfg(test)]

const DOCUMENT_LIMIT: usize = 50 * 1024 * 1024;

#[derive(Clone, Copy, Eq, PartialEq)]
struct Tag(u8);

#[derive(Clone, Copy, Eq, PartialEq)]
struct Digest(u8);

#[derive(Clone, Copy, Eq, PartialEq)]
struct Bytes(usize);

#[derive(Clone, Copy, Eq, PartialEq)]
struct Metadata {
    tag: Tag,
    digest: Digest,
    length: Bytes,
}

#[derive(Clone, Copy)]
struct Segment {
    first: Bytes,
    last: Bytes,
}

#[derive(Clone, Copy)]
struct Prefix<'a> {
    meta: Metadata,
    bytes: &'a [u8],
}

#[derive(Clone, Copy)]
enum Grant {
    Current,
    Lost,
}

#[derive(Clone, Copy)]
enum Reply<'a> {
    Whole(Metadata, &'a [u8]),
    Partial(Segment, Metadata, &'a [u8]),
}

#[derive(Debug, Eq, PartialEq)]
enum Refusal {
    Denied,
    Inconsistent,
    Digest,
    Capacity,
}

fn recover(
    grant: Grant,
    saved: Prefix<'_>,
    reply: Reply<'_>,
    inspect: impl FnOnce(&[u8]) -> Digest,
) -> Result<Vec<u8>, Refusal> {
    match grant {
        Grant::Lost => return Err(Refusal::Denied),
        Grant::Current => {}
    }
    let (meta, prefix, body) = match reply {
        Reply::Whole(meta, body) => {
            if meta.tag == saved.meta.tag && meta != saved.meta {
                return Err(Refusal::Inconsistent);
            }
            (meta, &[][..], body)
        }
        Reply::Partial(range, meta, body) => {
            if meta != saved.meta
                || range.first.0 != saved.bytes.len()
                || range.last.0.checked_add(1) != Some(meta.length.0)
                || body.is_empty()
            {
                return Err(Refusal::Inconsistent);
            }
            (meta, saved.bytes, body)
        }
    };
    if !(1..=DOCUMENT_LIMIT).contains(&meta.length.0)
        || prefix.len().checked_add(body.len()) != Some(meta.length.0)
    {
        return Err(Refusal::Inconsistent);
    }
    let mut result = Vec::new();
    if result.try_reserve_exact(meta.length.0).is_err() {
        return Err(Refusal::Capacity);
    }
    result.extend_from_slice(prefix);
    result.extend_from_slice(body);
    if inspect(&result) != meta.digest {
        return Err(Refusal::Digest);
    }
    Ok(result)
}

const RESPONSES: &[u8; 63] = include_bytes!("../responses.bin");
const CURRENT: &[u8] = b"abcdef";
const OLD: &[u8] = b"ABCDEFGH";
const HEAD: Metadata = Metadata {
    tag: Tag(2),
    digest: Digest(9),
    length: Bytes(6),
};
const SUFFIX: Segment = Segment {
    first: Bytes(2),
    last: Bytes(5),
};

fn known_fixture(bytes: &[u8]) -> Digest {
    if bytes == CURRENT {
        HEAD.digest
    } else {
        Digest(0)
    }
}

fn prefix() -> Prefix<'static> {
    Prefix {
        meta: HEAD,
        bytes: b"ab",
    }
}

fn recovered_files() -> Result<Vec<u8>, Refusal> {
    const RETAINED: usize = 3;
    let mut output = Vec::new();
    let mut bodies = RESPONSES.as_slice();
    for first in 0..CURRENT.len() {
        let (body, remaining) = bodies
            .split_at_checked(CURRENT.len() - first)
            .ok_or(Refusal::Inconsistent)?;
        let saved = Prefix {
            meta: HEAD,
            bytes: CURRENT.get(..first).ok_or(Refusal::Inconsistent)?,
        };
        let segment = Segment {
            first: Bytes(first),
            ..SUFFIX
        };
        let reply = Reply::Partial(segment, HEAD, body);
        let file = recover(Grant::Current, saved, reply, known_fixture)?;
        assert_eq!(file, CURRENT, "suffix from {first}");
        if first == RETAINED {
            output.extend_from_slice(&file);
        }
        bodies = remaining;
    }
    for first in 1..OLD.len() {
        let (body, remaining) = bodies
            .split_at_checked(CURRENT.len())
            .ok_or(Refusal::Inconsistent)?;
        let meta = Metadata {
            tag: Tag(1),
            digest: Digest(1),
            length: Bytes(OLD.len()),
        };
        let saved = Prefix {
            meta,
            bytes: OLD.get(..first).ok_or(Refusal::Inconsistent)?,
        };
        let reply = Reply::Whole(HEAD, body);
        let file = recover(Grant::Current, saved, reply, known_fixture)?;
        assert_eq!(file, CURRENT, "replace after {first}");
        if first == RETAINED {
            let same_length = Prefix {
                bytes: saved.bytes,
                meta: Metadata {
                    tag: Tag(3),
                    digest: Digest(3),
                    length: Bytes(CURRENT.len()),
                },
            };
            let replaced = recover(Grant::Current, same_length, reply, known_fixture)?;
            assert_eq!(replaced, CURRENT);
            output.push(b'|');
            output.extend_from_slice(&replaced);
        }
        if first == OLD.len() - 1 {
            output.push(b'|');
            output.extend_from_slice(&file);
        }
        bodies = remaining;
    }
    assert_eq!(bodies, b"");
    Ok(output)
}

#[test]
fn recover_depot_receipts() -> std::io::Result<()> {
    use std::io::Write as _;

    let files = recovered_files().map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let mut output = std::io::stdout().lock();
    output.write_all(b"recovered-v1 ")?;
    output.write_all(&files)?;
    writeln!(output)
}

fn rejected_before_inspection(grant: Grant, reply: Reply<'_>, expected: Refusal) {
    let mut inspected = false;
    let result = recover(grant, prefix(), reply, |_| {
        inspected = true;
        Digest(0)
    });
    assert_eq!(result, Err(expected));
    assert!(!inspected);
}

#[test]
fn a_partial_response_must_match_the_saved_version_and_exact_remainder() {
    let body = b"cdef";
    let wrong = [
        Reply::Partial(
            SUFFIX,
            Metadata {
                tag: Tag(3),
                ..HEAD
            },
            body,
        ),
        Reply::Partial(
            SUFFIX,
            Metadata {
                digest: Digest(1),
                ..HEAD
            },
            body,
        ),
        Reply::Partial(
            SUFFIX,
            Metadata {
                length: Bytes(7),
                ..HEAD
            },
            body,
        ),
        Reply::Partial(
            Segment {
                first: Bytes(1),
                ..SUFFIX
            },
            HEAD,
            body,
        ),
        Reply::Partial(
            Segment {
                first: Bytes(3),
                ..SUFFIX
            },
            HEAD,
            body,
        ),
        Reply::Partial(
            Segment {
                last: Bytes(4),
                ..SUFFIX
            },
            HEAD,
            body,
        ),
        Reply::Partial(
            Segment {
                last: Bytes(usize::MAX),
                ..SUFFIX
            },
            HEAD,
            body,
        ),
        Reply::Partial(SUFFIX, HEAD, b"def"),
        Reply::Partial(SUFFIX, HEAD, b"bcdef"),
        Reply::Whole(HEAD, body),
    ];
    for response in wrong {
        rejected_before_inspection(Grant::Current, response, Refusal::Inconsistent);
    }
}

#[test]
fn no_recovery_after_loss_of_access_or_bad_content() {
    for reply in [
        Reply::Whole(HEAD, CURRENT),
        Reply::Partial(SUFFIX, HEAD, b"cdef"),
    ] {
        rejected_before_inspection(Grant::Lost, reply, Refusal::Denied);
        assert_eq!(
            recover(Grant::Current, prefix(), reply, |_| Digest(0)),
            Err(Refusal::Digest)
        );
    }
    let damaged = Prefix {
        bytes: b"ax",
        ..prefix()
    };
    let reply = Reply::Partial(SUFFIX, HEAD, b"cdef");
    assert_eq!(
        recover(Grant::Current, damaged, reply, known_fixture),
        Err(Refusal::Digest)
    );
    let wrong = Reply::Partial(SUFFIX, HEAD, b"cdxf");
    assert_eq!(
        recover(Grant::Current, prefix(), wrong, known_fixture),
        Err(Refusal::Digest)
    );
}

#[test]
fn no_empty_or_excessive_receipt_and_no_version_reuse() {
    for meta in [
        Metadata {
            length: Bytes(0),
            tag: Tag(4),
            ..HEAD
        },
        Metadata {
            length: Bytes(50 * 1024 * 1024 + 1),
            tag: Tag(4),
            ..HEAD
        },
        Metadata {
            digest: Digest(4),
            ..HEAD
        },
        Metadata {
            length: Bytes(5),
            ..HEAD
        },
    ] {
        let body = vec![0; meta.length.0];
        let reply = Reply::Whole(meta, &body);
        rejected_before_inspection(Grant::Current, reply, Refusal::Inconsistent);
    }
}
```
