# OAuth reply cases for draft.3

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Reply checks](reply-checks.md#decoded-replies) · [Nonce shape](proof.json)

## Cases

Save this block as `src/response_cases.rs` in the isolated trial. On
23 December 2026 the six base tests and these six tests passed on Windows
x86-64 with Rust 1.100.1, alongside formatting, Clippy and rustdoc.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cross-check both token operations and all three OAuth response roles.

use std::io;
use std::time::Duration;

use super::super::{MAX_BODY_BYTES, MAX_OPAQUE, VERIFY, Value};
use super::{Decision, Request, Response, Status};
use Decision::{Challenge, Display, Empty, Issued, Pending, SlowDown, Stop};
use Request::{Device, Poll, Renew, Revoke};
use Status::{BadRequest, Success};
use Value::{Seconds, Text};

const ROLES: [Request; 4] = [Device, Poll, Renew, Revoke];
const ERRORS: [&str; 13] = [
    "invalid_request",
    "invalid_client",
    "unauthorized_client",
    "invalid_grant",
    "unsupported_grant_type",
    "invalid_scope",
    "authorization_pending",
    "slow_down",
    "access_denied",
    "expired_token",
    "invalid_dpop_proof",
    "use_dpop_nonce",
    "unexpected",
];

fn issue(kind: &str, seconds: u64) -> [(&'static str, Value<'_>); 4] {
    [
        ("access_token", Text("synthetic")),
        ("refresh_token", Text("fixture")),
        ("token_type", Text(kind)),
        ("expires_in", Seconds(seconds)),
    ]
}

fn response<'a>(status: Status<'a>, fields: &'a [(&'a str, Value<'a>)]) -> Response<'a> {
    Response {
        status,
        fields,
        bytes: MAX_BODY_BYTES,
        nonces: &["sample"],
    }
}

#[test]
fn refusal_requires_the_right_request_and_no_decoded_fields() {
    for request in ROLES {
        for status in [
            Status::TooManyRequests(&["60"]),
            Status::Unavailable(&["60"]),
        ] {
            let refusal = Response {
                bytes: 0,
                ..response(status, &[])
            };
            let allowed = request == Device || matches!(status, Status::Unavailable(_));
            let wait = Decision::Refused(Duration::from_secs(60));
            assert_eq!(refusal.check(request), allowed.then_some(wait));
            let inconsistent = Response {
                fields: &[("error", Text("use_dpop_nonce"))],
                ..refusal
            };
            assert_eq!(inconsistent.check(request), None);
        }
    }
}

#[test]
fn schema_decisions() -> io::Result<()> {
    use std::io::Write as _;
    let mut trace = String::new();
    let mut record = |accepted: bool| trace.push(if accepted { '1' } else { '0' });
    for request in [Poll, Renew] {
        for seconds in 0..=301 {
            let result = response(Success, &issue("DPoP", seconds)).check(request);
            assert_eq!(result, (1..=300).contains(&seconds).then_some(Issued));
            record(result.is_some());
        }
        for kind in ["Bearer", "bearer", "dpop", ""] {
            let result = response(Success, &issue(kind, 300)).check(request);
            assert_eq!(result, None);
            record(result.is_some());
        }
    }
    for request in ROLES {
        for code in ERRORS {
            let result = response(BadRequest, &[("error", Text(code))]).check(request);
            record(result.is_some());
        }
    }
    let authorised = issue("DPoP", 1);
    for byte in 0..=127u8 {
        let value = char::from(byte).to_string();
        let reply = Response {
            nonces: &[&value],
            ..response(Success, &authorised)
        };
        record(reply.check(Poll).is_some());
    }
    writeln!(io::stdout().lock(), "responses-v3 {trace}")
}

#[test]
fn errors_cannot_restart_a_different_exchange() {
    for (request, allowed) in ROLES.into_iter().zip([6, 12, 12, 4]) {
        let mut accepted = 0;
        for code in ERRORS {
            let entry = ("error", Text(code));
            let result = response(BadRequest, &[entry]).check(request);
            if let Some(decision) = result {
                accepted += 1;
                let expected = if code == "use_dpop_nonce" {
                    Challenge
                } else if request == Poll && code == "authorization_pending" {
                    Pending
                } else if request == Poll && code == "slow_down" {
                    SlowDown
                } else {
                    Stop
                };
                assert_eq!(decision, expected, "{request:?} {code}");
            }
            assert_eq!(response(Success, &[entry]).check(request), None);
            assert_eq!(response(BadRequest, &[entry, entry]).check(request), None);
            let extra = ("detail", Text("extra"));
            assert_eq!(response(BadRequest, &[entry, extra]).check(request), None);
        }
        assert_eq!(accepted, allowed);
    }
}

#[test]
fn success_depends_on_the_original_request_and_body() {
    let challenge = [
        ("device_code", Text("synthetic")),
        ("user_code", Text("ABCDE-FGHJK")),
        ("verification_uri", Text(VERIFY)),
        ("expires_in", Seconds(600)),
    ];
    for request in ROLES {
        let empty = Response {
            bytes: 0,
            ..response(Success, &[])
        };
        assert_eq!(empty.check(request), (request == Revoke).then_some(Empty));
        assert_eq!(response(Success, &[]).check(request), None);
        assert_eq!(
            Response {
                status: BadRequest,
                ..empty
            }
            .check(request),
            None
        );
        assert_eq!(
            response(Success, &challenge).check(request),
            (request == Device).then_some(Display)
        );
        let fields = issue("DPoP", 300);
        let tokens = response(Success, &fields);
        assert_eq!(
            tokens.check(request),
            matches!(request, Poll | Renew).then_some(Issued)
        );
        assert_eq!(
            Response {
                nonces: &[],
                ..tokens
            }
            .check(request),
            None
        );
        assert_eq!(Response { bytes: 0, ..tokens }.check(request), None);
        assert_eq!(
            Response {
                status: BadRequest,
                ..tokens
            }
            .check(request),
            None
        );
    }
}

#[test]
fn each_role_requires_one_valid_nonce_even_on_error() {
    let fields = [("error", Text("use_dpop_nonce"))];
    for request in ROLES {
        let reply = response(BadRequest, &fields);
        assert_eq!(reply.check(request), Some(Challenge));
        for nonces in [
            &[][..],
            &[""],
            &["one", "two"],
            &["same", "same"],
            &["a b"],
            &["á"],
            &["line\n"],
        ] {
            assert_eq!(Response { nonces, ..reply }.check(request), None);
        }
        for bytes in [0, MAX_BODY_BYTES + 1] {
            assert_eq!(Response { bytes, ..reply }.check(request), None);
        }
    }
}

#[test]
fn issued_values_are_unique_bounded_and_typed() -> Result<(), &'static str> {
    let fields = issue("DPoP", 300);
    let mut reordered = fields;
    reordered.reverse();
    for request in [Poll, Renew] {
        assert_eq!(response(Success, &reordered).check(request), Some(Issued));
        let mut extra = fields.to_vec();
        extra.push(("detail", Text("absent")));
        assert_eq!(response(Success, &extra).check(request), None);
        for (index, (name, _)) in fields.iter().enumerate() {
            let mut short = fields.to_vec();
            short.remove(index);
            assert_eq!(response(Success, &short).check(request), None);
            let mut duplicate = short;
            duplicate.extend_from_within(..1);
            assert_eq!(response(Success, &duplicate).check(request), None);
            for invalid in [
                Text(""),
                Text("x!"),
                Text(&"x".repeat(MAX_OPAQUE + 1)),
                Seconds(0),
            ] {
                let mut changed = fields;
                *changed.get_mut(index).ok_or("missing field")? = (name, invalid);
                assert_eq!(response(Success, &changed).check(request), None);
            }
        }
    }
    Ok(())
}
```

## Compare with the schemas

In the same PowerShell 7.7.1 session as the [response definitions](reply-checks.md#response-definitions),
set `$trial` to the absolute path of the temporary Cargo project.
The comparison reads one decision per case in order. A valid error shape
still requires the action associated with that error. The Rust tests check
those actions separately.

| Inputs | Tested | Accepted shapes |
|---|---:|---:|
| Poll and renewal, seconds from 0 to 301 and four other token spellings each | 612 | 600 |
| Thirteen errors for each of the four requests | 52 | 34 |
| Single ASCII characters as nonce values | 128 | 92 |

All 792 decisions agreed. These examples test the decoded response contract.
Independent byte validation and product interoperability remain open.

```powershell
function Get-ReplyBit($Value, [string]$Schema) {
    $payload = ConvertTo-Json -InputObject $Value -Depth 16 -Compress
    if (Test-Json -Json $payload -Schema $Schema -ErrorAction SilentlyContinue) { return '1' }
    return '0'
}
$failureCodes = @(
    'invalid_request','invalid_client','unauthorized_client','invalid_grant',
    'unsupported_grant_type','invalid_scope','authorization_pending','slow_down',
    'access_denied','expired_token','invalid_dpop_proof','use_dpop_nonce','unexpected'
)
$nonceShape = @{
    type = 'object'
    required = @('value')
    properties = @{ value = $schemas['proof.json'].'$defs'.nonce }
} | ConvertTo-Json -Depth 16 -Compress
$bits = @(
    foreach ($operation in 'poll','renew') {
        $body = @{ access_token='synthetic'; refresh_token='fixture'; token_type='DPoP' }
        foreach ($seconds in 0..301) {
            $body.expires_in = $seconds
            Get-ReplyBit $body $issued
        }
        $body.expires_in = 300
        foreach ($kind in 'Bearer','bearer','dpop','') {
            $body.token_type = $kind
            Get-ReplyBit $body $issued
        }
    }
    foreach ($name in 'deviceFailure','failure','failure','revokeFailure') {
        $role = Get-DepotRole $name
        foreach ($code in $failureCodes) { Get-ReplyBit @{error=$code} $role }
    }
    foreach ($byte in 0..127) { Get-ReplyBit @{value=[string][char]$byte} $nonceShape }
)
if ($bits.Count -ne 792 -or @($bits -ceq '1').Count -ne 726) { throw 'Schema coverage' }
Push-Location -LiteralPath $trial
try {
    $out = cargo +1.100.1 test --locked --offline --lib -- responses::cases::schema_decisions --exact --quiet
    if ($LASTEXITCODE) { throw 'Reply trial' }
} finally {
    Pop-Location
}
$trace = @($out -cmatch '^responses-v3 ')
if (@($out -cmatch '^test result: ok\. 1 passed; 0 failed; 0 ignored;').Count -ne 1 -or
    $trace.Count -ne 1 -or
    ![string]::Equals($trace[0], 'responses-v3 ' + ($bits -join ''), [StringComparison]::Ordinal)) {
    throw 'Reply mismatch'
}
'Matched 792 decisions including 726 valid shapes.'
```
