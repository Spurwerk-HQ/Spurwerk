# OAuth replies by request in draft.3

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md#responses-and-retries) · [OpenAPI checks](checks.md) · [Cases](reply-cases.md)

## Coverage

Check a device request, a poll, a renewal and a revocation separately.
The original operation selects the response shape. A poll and a renewal
share the token endpoint. Only polling can continue on
`authorization_pending` or increase the delay on `slow_down`. Stop on
either during renewal. A nonce challenge still needs the outstanding
request, an unexpired deadline and a remaining retry before any action.
A nonce on a successful response never triggers a retry.

The trial checks the exact `DPoP` spelling emitted by Depot under
[authorisation.json](authorisation.json). OAuth clients compare token
types case-insensitively. The empty revocation success and mandatory
nonce on each final reply are choices for this profile.

Sources checked on 23 December 2026 include
[RFC 6749 §5.1](https://www.rfc-editor.org/rfc/rfc6749#section-5.1),
[RFC 8628 §3.5](https://www.rfc-editor.org/rfc/rfc8628#section-3.5),
[RFC 7009 §2.2](https://www.rfc-editor.org/rfc/rfc7009#section-2.2)
and [RFC 9449 §§5, 8 and 9](https://www.rfc-editor.org/rfc/rfc9449#section-5).

## Response definitions

Run this block after both [offline checks](checks.md) in the same PowerShell
session. It removes each mandatory header, switches or drops JSON roles,
adds another media type or adds content to a successful revocation.
Each change must fail for its own reason. The check restores the definition
after every attempt. All 34 changes failed as expected on Windows.

```powershell
$checked = 0
foreach ($name in 'device','token','revoke') {
    foreach ($code in '200','400') {
        $reply = $api.paths["/v0/oauth/$name"].post.responses[$code]
        foreach ($header in 'Cache-Control','Pragma','DPoP-Nonce') {
            $reason = if ($header -ceq 'DPoP-Nonce') { 'Nonce' } else { 'OAuth cache' }
            Assert-DepotResponseControl $api $old @($reply.headers,$header,$null,$reason)
            $checked++
        }
        if ($name -ceq 'revoke' -and $code -ceq '200') {
            Assert-DepotResponseControl $api $old @($reply,'content',@{},'Unexpected body')
            $checked++
            continue
        }
        $shape = $reply.content.'application/json'.schema
        $wrong = if ($name -ceq 'token' -and $code -ceq '200') { 'challenge' } else { 'issued' }
        foreach ($change in @(
            @($reply,'content',$null,'OAuth body'),
            @($reply.content,'text/plain',@{},'OAuth body'),
            @($shape,'$ref',('./authorisation.json#/$defs/' + $wrong),'OAuth body')
        )) {
            Assert-DepotResponseControl $api $old $change
            $checked++
        }
    }
}
Assert-DepotProtection $api $old
if ($checked -ne 34) { throw 'OAuth coverage' }
'Rejected all 34 altered OAuth responses.'
```

## Capacity refusals

The [device admission rules](../0.1.0-draft.2/authorisation.md#refusing-new-attempts)
allow 429 only when starting a device attempt. The [current contract](openapi.json)
allows 503 on each OAuth operation. Both require an empty body, one
valid nonce and exactly one positive delay. Keep each `Retry-After`
field value separate after HTTP whitespace handling. Accept ASCII
decimal digits including leading zeroes if the seconds fit a non-zero
`u64`. Refuse malformed, repeated or unrepresentable values.

A refusal carries a duration from receipt. It cannot grant access,
acknowledge revocation or trigger a retry. Starting again requires a
fresh user action after the wait. The HTTP adapter remains responsible
for header limits, cache directives and checking that the deadline
fits its clock before scheduling any user prompt. The examples take
fixed header values and read no HTTP stream.

Checked on 23 December 2026 against
[RFC 9110 §10.2.3](https://www.rfc-editor.org/rfc/rfc9110.html#section-10.2.3),
[RFC 6585 §4](https://www.rfc-editor.org/rfc/rfc6585.html#section-4)
and [RFC 9449 §8](https://www.rfc-editor.org/rfc/rfc9449.html#section-8).
The positive seconds requirement belongs to the Depot profile.

## Decoded replies

Use the [isolated trial](../0.1.0-draft.2/authorisation-trial.md#reproduction)
in a fresh temporary directory. Reuse its manifest, lock and decoded field
helpers. Append a blank line and `mod responses;` to the temporary copy of
`src/lib.rs`. Save this block as `src/responses.rs` and the
[test cases](reply-cases.md) next to it before running the four Cargo checks.
Keep the target directory inside the temporary area.

The [raw cases](raw-replies.md) exercise the same policy with the flat reader.
These examples use inert pairs and an independently supplied byte count.
Keep all field names and all nonce occurrences. Only the device challenge
uses the earlier shape check. Issuance and failure decisions use draft.3.
The trial covers 200, 400, 429 and 503. No raw decoding, signature verification, live exchange or storage
takes place. The caller still has to check length, encoding, integer spelling,
header limits and that the reply belongs to a current request.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decisions on decoded synthetic draft.3 OAuth responses.

use std::time::Duration;

use super::{Fields, MAX_ACCESS, MAX_BODY_BYTES, MAX_FIELDS, MAX_OPAQUE, Shape, Value};
use Value::Seconds;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Request {
    Device,
    Poll,
    Renew,
    Revoke,
}

#[derive(Clone, Copy)]
enum Status<'a> {
    Success,
    BadRequest,
    TooManyRequests(&'a [&'a str]),
    Unavailable(&'a [&'a str]),
}

#[derive(Debug, Eq, PartialEq)]
enum Decision {
    Refused(Duration),
    Display,
    Issued,
    Empty,
    Pending,
    SlowDown,
    Challenge,
    Stop,
}

struct Response<'a> {
    status: Status<'a>,
    nonces: &'a [&'a str],
    bytes: usize,
    fields: &'a [(&'a str, Value<'a>)],
}

impl Response<'_> {
    fn check(&self, request: Request) -> Option<Decision> {
        let [nonce] = self.nonces else { return None };
        if nonce.is_empty()
            || !nonce
                .bytes()
                .all(|b| matches!(b, b'!' | b'#'..=b'[' | b']'..=b'~'))
            || self.bytes > MAX_BODY_BYTES
            || self.fields.len() > MAX_FIELDS
        {
            return None;
        }
        if self.bytes == 0 {
            if !self.fields.is_empty() {
                return None;
            }
            return match (self.status, request) {
                (Status::Success, Request::Revoke) => Some(Decision::Empty),
                (Status::TooManyRequests(values), Request::Device)
                | (Status::Unavailable(values), _) => refusal(values),
                (Status::Success | Status::BadRequest | Status::TooManyRequests(_), _) => None,
            };
        }
        let fields = Fields(self.fields);
        match self.status {
            Status::Success => match request {
                Request::Device => Shape::Challenge
                    .accepts(self.fields, self.bytes)
                    .then_some(Decision::Display),
                Request::Poll | Request::Renew => {
                    let issued = self.fields.len() == 4
                        && fields.identifier("access_token", MAX_OPAQUE)
                        && fields.identifier("refresh_token", MAX_OPAQUE)
                        && fields.text("token_type") == Some("DPoP")
                        && matches!(fields.get("expires_in"), Some(Seconds(1..=MAX_ACCESS)));
                    issued.then_some(Decision::Issued)
                }
                Request::Revoke => None,
            },
            Status::TooManyRequests(_) | Status::Unavailable(_) => None,
            Status::BadRequest => {
                if self.fields.len() != 1 {
                    return None;
                }
                request.failure(fields.text("error")?)
            }
        }
    }
}

fn refusal(values: &[&str]) -> Option<Decision> {
    use std::num::NonZeroU64;

    let [value] = values else { return None };
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let seconds = value.parse::<NonZeroU64>().ok()?;
    Some(Decision::Refused(Duration::from_secs(seconds.get())))
}

impl Request {
    fn failure(self, error: &str) -> Option<Decision> {
        use Decision::{Challenge, Pending, SlowDown, Stop};
        use Request::{Device, Poll, Renew};

        match (self, error) {
            (_, "use_dpop_nonce") => Some(Challenge),
            (Poll, "authorization_pending") => Some(Pending),
            (Poll, "slow_down") => Some(SlowDown),
            (_, "invalid_request" | "invalid_client" | "invalid_dpop_proof")
            | (Device | Poll | Renew, "unauthorized_client" | "invalid_scope")
            | (
                Poll | Renew,
                "invalid_grant" | "unsupported_grant_type" | "access_denied" | "expired_token",
            )
            | (Renew, "authorization_pending" | "slow_down") => Some(Stop),
            _ => None,
        }
    }
}

#[path = "response_cases.rs"]
mod cases;
```
