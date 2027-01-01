# Recovering an interrupted upload

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Conformance](checks.md) · [OpenAPI](openapi.json)

## Expected decisions

Exercise [ADR-0029 rule 8](../../../adr/0029-spurwerk-depot-inventory-interface.md)
with a synthetic eight-byte document. Interrupt the transfer at every
prefix, including zero and all eight bytes. No append is in flight when
checking the position. The whole source remains available. A full prefix
alone cannot confirm storage.

| Request or condition | Decision at prefix length `n` |
|---|---|
| Retrieve progress | `Pn` permits resumption at byte offset `n`. |
| Append from an incorrect position, first with more to come and then as the last piece | Each `Mn` reports a mismatch with the same stored length. Use position one if `n` is zero and zero otherwise. |
| Remove the member right, remove the pairing right or change the owner | Each loss produces `D` on retrieval and `D` on a stale final append. No position is usable. |
| Original caller retrieves progress again | `Pn` confirms unchanged state. |
| Retrieve progress exactly 24 hours after creation | `E` ends recovery. |

Each client compares all 99 decisions with [Depot's independent test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/81a08d20d2ad2efdf3dfd85f241ca8df88762646cccd46db17dc59135590e558/crates/media-study/tests/upload.rs).
The Rust example models decoded outcomes. The separate description check
covers the HTTP contract. Neither performs a transfer, parses headers or
approves a connection under D7.

## Check the description

Run the [general schema checks](checks.md) and
[upload response field checks](wire-check/README.md#upload-response-fields) first. Then run this block in
PowerShell 7 from the Spurwerk root. The offset bound is the draft's
50 MiB document maximum. Individual replies are also bounded by the
declared length in the client trial.

```powershell
$ErrorActionPreference = 'Stop'
$base = 'docs/spec/depot/0.1.0-draft.2'
$spec = Get-Content -Raw -LiteralPath (Join-Path $base 'openapi.json')
function Assert-UploadResponses($api) {
    $route = $api.paths['/v0/inventories/{inventory}/uploads/{upload}']
    $head = $route.head.responses
    $patch = $route.patch.responses
    if ($head.Count -ne 2 -or !$head.Contains('204') -or !$head.Contains('default')) {
        throw 'Unexpected HEAD responses'
    }
    foreach ($reply in $head.Values) {
        if ($reply.Contains('$ref') -or $reply.Contains('content')) {
            throw 'HEAD must be bodyless'
        }
    }
    $headers = $head['204'].headers
    if ($headers['Upload-Limit'].required -isnot [bool] -or !$headers['Upload-Limit'].required -or
        $headers['Cache-Control'].'$ref' -cne '#/components/headers/noStore' -or
        $api.components.headers.noStore.required -isnot [bool] -or !$api.components.headers.noStore.required -or
        $api.components.headers.noStore.schema.const -cne 'no-store') {
        throw 'Missing retrieval policy'
    }
    foreach ($reply in $head['204'], $patch['409']) {
        $offset = $reply.headers['Upload-Offset']
        if ($offset.required -isnot [bool] -or !$offset.required -or
            $offset.schema.type -cne 'integer' -or
            $offset.schema.minimum -ne 0 -or $offset.schema.maximum -ne 52428800) {
            throw 'Invalid required offset'
        }
    }
    foreach ($status in '201','204','409') {
        $flag = $patch[$status].headers['Upload-Complete']
        $expected = if ($status -eq '201') { '?1' } else { '?0' }
        if ($flag.required -isnot [bool] -or !$flag.required -or $flag.schema.const -cne $expected) {
            throw "Wrong completion flag on $status"
        }
    }
    $problem = './exchange.json#/$defs/problem'
    if ($patch['409'].content['application/problem+json'].schema.'$ref' -cne $problem -or
        $patch.default.'$ref' -cne '#/components/responses/problem' -or
        $route.delete.responses.default.'$ref' -cne '#/components/responses/problem' -or
        $api.components.responses.problem.content['application/problem+json'].schema.'$ref' -cne $problem) {
        throw 'Missing problem response'
    }
}
Assert-UploadResponses ($spec | ConvertFrom-Json -AsHashtable)
```

On 22 December 2026 the general OpenAPI check accepted both original
errors. PowerShell 7.7.1 passed the corrected description and all 38
exchange examples. Ten temporary changes failed the targeted check.
They restored a problem reference on a failed query, added content to
a successful query, raised the bound, weakened cache protection,
removed or inverted the mismatch flag, made the mismatch position
optional, inverted either success flag or changed the cancellation
error reference. The original passed again.

Use the separate [interim comparison](interim-comparison.md) to check
progress during creation and append. It reuses the position decision
below after an interruption.

## Maximum document

Corrected 2026-12-23. The 3 MiB HEIC [example](examples/upload.json)
covers a photo. Use the [Depot document trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/c28884395df5b0e45e3fe956c7a37d082581ea194d69a089fa5e6022057352d7/crates/media-study/tests/upload/document.rs)
and the [joint comparison](comparison-suite.md) for the 50 MiB limit.

Fill each MiB with its zero-based index as a byte. Interrupt after ten
blocks. Depot checks every byte of the completed result before emitting
`document-v1` with the decimal offset, 50 two-digit hexadecimal block
markers and the whole digest in lowercase hex, separated by colons.
Both clients must resume at 10,485,760, emit only markers 10 through 49
in order and reject a position beyond the declared length.

Reconstruct the bytes one block at a time. Compare the resulting SHA-256
with the declaration and the expected whole representation digest
`sha-256=:LrTOREvJANcvD9Z03lqIgHCam0CJ+tXcQZESdpZLrUA=:`. Check the
generated document declaration under both the exchange and upload rules.
The synthetic bytes exercise transfer boundaries. The PDF media type
tests the declaration only. File inspection and storage are simulated.

## Reproduction

Use the [save trial](save-trial.md#reproduction) in a fresh scratch
package with Rust 1.100.1 under the same isolated exception. Append
these lines to `tests/save.rs` and save the final Rust block below as
`tests/save/upload.rs`.

```rust
#[path = "save/upload.rs"]
mod upload;
```

Set `$trial` to that directory, `$depot` to the Depot checkout and
`$outputRoot` to a separate temporary build directory. Use the
`Get-DepotTrace` and `Write-DepotSample` functions from the
[comparison procedure](comparison-checks.md#run-both-comparisons).
Stop after the two function definitions and run this block instead of
the remaining comparisons.

```powershell
$expected = (0..8 | ForEach-Object { "P$($_)M$($_)M$($_)DDDDDDP$($_)E" }) -join ''
$sample = Get-DepotTrace $depot upload upload_recovery_matrix 'upload-recovery-v1 ' @('-p','spwk-depot-media-study')
Write-DepotSample 'upload.bin' $sample $expected
```

Run the [four package checks](authorisation-trial.md#reproduction)
with build output under the task directory. On Windows x86-64 on
22 December 2026 all six authorisation and ten save tests passed,
including the two upload tests. Formatting, Clippy and rustdoc passed.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoded upload recovery decisions for both synthetic clients.

use core::fmt::{self, Write as _};

use super::{Binding, Grant, Installation, OWNER};

const HEADLESS: Binding = Binding {
    installation: Installation(14),
    grant: Grant(15),
    ..OWNER
};
const DOCUMENT: &[u8] = b"abcdefgh";
const SAMPLE: &[u8] = include_bytes!("../../upload.bin");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Offset(usize);

#[derive(Clone, Copy)]
enum Access {
    Current(Binding),
    MemberLost,
    PairingLost,
}

#[derive(Clone, Copy)]
enum Request {
    Head,
    More(Offset),
    Final(Offset),
}

#[derive(Clone, Copy)]
enum Reply {
    Position(Option<Offset>),
    Mismatch {
        current: Option<Offset>,
        complete: Option<bool>,
    },
    Expired,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Decision {
    Resume(Offset),
    Reconcile(Offset),
    Denied,
    Expired,
    Invalid,
}

fn review(
    limit: Offset,
    owner: Binding,
    access: Access,
    request: Request,
    reply: Reply,
) -> Decision {
    if !matches!(access, Access::Current(active) if active == owner) {
        return Decision::Denied;
    }
    match (request, reply) {
        (Request::Head, Reply::Position(Some(at))) if at.0 <= limit.0 => Decision::Resume(at),
        (
            Request::More(sent) | Request::Final(sent),
            Reply::Mismatch {
                current: Some(at),
                complete: Some(false),
            },
        ) if at != sent && at.0 <= limit.0 => Decision::Reconcile(at),
        (_, Reply::Expired) => Decision::Expired,
        (_, Reply::Position(_) | Reply::Mismatch { .. }) => Decision::Invalid,
    }
}

fn record(output: &mut String, decision: Decision) -> fmt::Result {
    match decision {
        Decision::Resume(Offset(at)) => write!(output, "P{at}")?,
        Decision::Reconcile(Offset(at)) => write!(output, "M{at}")?,
        Decision::Denied => output.push('D'),
        Decision::Expired => output.push('E'),
        Decision::Invalid => return Err(fmt::Error),
    }
    Ok(())
}

#[test]
fn both_clients_match_depot_after_interruption() -> fmt::Result {
    for (owner, other) in [(OWNER, HEADLESS), (HEADLESS, OWNER)] {
        let mut output = String::new();
        for n in 0..=DOCUMENT.len() {
            let at = Some(Offset(n));
            let head = Reply::Position(at);
            let mismatch = Reply::Mismatch {
                current: at,
                complete: Some(false),
            };
            let current = Access::Current(owner);
            let stale = Offset(usize::from(n == 0));
            let mut observe = |access, request, reply| {
                record(
                    &mut output,
                    review(Offset(DOCUMENT.len()), owner, access, request, reply),
                )
            };
            observe(current, Request::Head, head)?;
            observe(current, Request::More(stale), mismatch)?;
            observe(current, Request::Final(stale), mismatch)?;
            for lost in [
                Access::MemberLost,
                Access::PairingLost,
                Access::Current(other),
            ] {
                observe(lost, Request::Head, head)?;
                observe(lost, Request::Final(stale), mismatch)?;
            }
            observe(current, Request::Head, head)?;
            observe(current, Request::Head, Reply::Expired)?;
        }
        assert_eq!(output.as_bytes(), SAMPLE);
    }
    Ok(())
}

#[test]
fn neither_client_can_resume_from_missing_or_inconsistent_evidence() {
    let absent = Offset(DOCUMENT.len() + 1);
    for owner in [OWNER, HEADLESS] {
        let check = |request, reply| {
            review(
                Offset(DOCUMENT.len()),
                owner,
                Access::Current(owner),
                request,
                reply,
            )
        };
        let mismatch = |current, complete| Reply::Mismatch { current, complete };
        let start = Some(Offset(0));
        for at in [None, Some(absent)] {
            assert_eq!(check(Request::Head, Reply::Position(at)), Decision::Invalid);
        }
        assert_eq!(
            check(Request::Head, mismatch(start, Some(false))),
            Decision::Invalid
        );
        for append in [Request::More(Offset(1)), Request::Final(Offset(1))] {
            for at in [None, Some(absent), Some(Offset(1))] {
                assert_eq!(check(append, mismatch(at, Some(false))), Decision::Invalid);
            }
            for complete in [None, Some(true)] {
                assert_eq!(check(append, mismatch(start, complete)), Decision::Invalid);
            }
            assert_eq!(check(append, Reply::Position(start)), Decision::Invalid);
        }
    }
}

#[test]
fn document_suffix() -> std::io::Result<()> {
    use std::io::{self, Write as _};

    const PIECE: usize = 1024 * 1024;
    const SIZE: usize = 50 * PIECE;
    const PAUSE: usize = 10 * PIECE;
    let mut result = String::new();
    for owner in [OWNER, HEADLESS] {
        let head = |at| {
            review(
                Offset(SIZE),
                owner,
                Access::Current(owner),
                Request::Head,
                Reply::Position(Some(Offset(at))),
            )
        };
        assert_eq!(head(SIZE + 1), Decision::Invalid);
        assert_eq!(head(SIZE), Decision::Resume(Offset(SIZE)));
        let Decision::Resume(Offset(start)) = head(PAUSE) else {
            return Err(io::Error::other("missing document offset"));
        };
        assert_eq!(start, PAUSE);
        for at in (start..SIZE).step_by(PIECE) {
            let marker = at / PIECE;
            write!(result, "{marker:02x}").map_err(io::Error::other)?;
        }
    }
    writeln!(io::stdout().lock(), "suffix-v1 {result}")
}
```
