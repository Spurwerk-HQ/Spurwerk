# OAuth reply bytes in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the fixtures](comparison-setup.md#run) · [Decoded decisions](reply-checks.md)

## Scope

Read the original bytes with the [flat reader](../0.1.0-draft.2/wire-check/src/flat.rs).
Pass the resulting fields and the actual length to the draft.3 policy.
The reader limits the body to 16 KiB before decoding, rejects duplicate
decoded names and consumes exactly one object. Use unsigned integer
tokens for seconds. A decimal point or exponent is a failure even when
the value would compare equal after conversion. The one empty success
belongs to revocation and still requires the nonce.

The eight tests cover both token operations, device authorisation, the
body limit, malformed replies, nonce challenges, revocation and
[capacity refusals](reply-checks.md#capacity-refusals). They
use fixed status and header inputs. Transport limits, request correlation,
proof verification and arbitrary external input remain outside the trial.
The [seconds profile](../0.1.0-draft.2/authorisation.md#seconds-in-json-replies)
and [request rules](reply-checks.md#coverage) apply to both clients.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Request-specific decisions on complete synthetic OAuth bodies.

use std::time::Duration;

use super::{Decision, Request, Response, Status};
use crate::authorisation::MAX_BODY_BYTES;
use crate::fixtures::ISSUED;
use crate::flat::{self, Refusal};
use Decision::{Challenge, Display, Empty, Issued, Pending, SlowDown, Stop};
use Request::{Device, Poll, Renew, Revoke};
use Status::{BadRequest, Success};

const NONCE: &[&str] = &["synthetic"];
const DEVICE: &str = concat!(
    r#"{"device_code":"synthetic","user_code":"ABCDE-FGHJK","expires_in":600,"#,
    r#""verification_uri":"https://depot.invalid/v0/oauth/verify","interval":5}"#,
);

fn check(
    request: Request,
    status: Status<'_>,
    nonces: &[&str],
    body: &[u8],
) -> Result<Decision, Refusal> {
    let decide = |fields: &[(&str, crate::authorisation::Value<'_>)]| {
        Response {
            status,
            nonces,
            bytes: body.len(),
            fields,
        }
        .check(request)
    };
    if body.is_empty() {
        return decide(&[]).ok_or(Refusal::Fields);
    }
    flat::read(body, decide)
}

#[test]
fn issued_grants_require_the_current_type_and_exact_seconds() {
    let issued = ISSUED.replace("Bearer", "DPoP");
    for request in [Poll, Renew] {
        assert_eq!(
            check(request, Success, NONCE, issued.as_bytes()).unwrap(),
            Issued
        );
        assert!(check(request, Success, NONCE, ISSUED.as_bytes()).is_err());
        for value in ["0", "301", "300.0", "3e2", "300.00000000000001", r#""300""#] {
            let body = issued.replace("300", value);
            assert!(check(request, Success, NONCE, body.as_bytes()).is_err());
        }
    }
}

#[test]
fn challenge_durations_are_positive_integer_tokens() {
    for (field, invalid) in [
        ("600", ["599", "601", "600.0", "6e2"]),
        (":5}", [":0}", ":601}", ":5.0}", ":5e0}"]),
    ] {
        for value in invalid {
            let body = DEVICE.replace(field, value);
            assert!(check(Device, Success, NONCE, body.as_bytes()).is_err());
        }
    }
    let omitted = DEVICE.replace(r#","interval":5"#, "");
    for body in [DEVICE, &omitted] {
        assert_eq!(
            check(Device, Success, NONCE, body.as_bytes()).unwrap(),
            Display
        );
    }
}

#[test]
fn actual_size_includes_whitespace_before_parsing() {
    let mut body = DEVICE.as_bytes().to_vec();
    body.resize(MAX_BODY_BYTES, b' ');
    assert_eq!(check(Device, Success, NONCE, &body).unwrap(), Display);
    body.push(b' ');
    assert!(matches!(
        check(Device, Success, NONCE, &body),
        Err(Refusal::Size)
    ));
    body[0] = 0xff;
    assert!(matches!(
        check(Device, Success, NONCE, &body),
        Err(Refusal::Size)
    ));
}

#[test]
fn reject_ambiguous_names_and_extra_bytes() {
    for body in [
        DEVICE.replace(r#""interval":5"#, r#""expires\u005fin":600"#),
        DEVICE.replace("ABCDE", r"ABCD\uffff"),
        format!("{DEVICE}{{}}"),
    ] {
        assert!(matches!(
            check(Device, Success, NONCE, body.as_bytes()),
            Err(Refusal::Envelope)
        ));
    }
}

#[test]
fn nonce_and_original_request_select_the_error_action() {
    let body = include_bytes!("../../current/nonce.json");
    for request in [Device, Poll, Renew, Revoke] {
        assert_eq!(check(request, BadRequest, NONCE, body).unwrap(), Challenge);
        assert!(check(request, Success, NONCE, body).is_err());
        assert!(check(request, BadRequest, &[], body).is_err());
        assert!(check(request, BadRequest, &["a", "b"], body).is_err());
    }
    for (error, expected) in [("slow_down", SlowDown), ("authorization_pending", Pending)] {
        let reply = format!(r#"{{"error":"{error}"}}"#);
        assert_eq!(
            check(Poll, BadRequest, NONCE, reply.as_bytes()).unwrap(),
            expected
        );
        assert_eq!(
            check(Renew, BadRequest, NONCE, reply.as_bytes()).unwrap(),
            Stop
        );
    }
}

#[test]
fn refusal_preserves_one_positive_delay_without_retrying() {
    for (field, seconds) in [("1", 1), ("0060", 60), ("601", 601)] {
        let delay = &[field];
        for status in [Status::TooManyRequests(delay), Status::Unavailable(delay)] {
            assert_eq!(
                check(Device, status, NONCE, b"").unwrap(),
                Decision::Refused(Duration::from_secs(seconds))
            );
        }
    }
    for field in [
        "",
        "0",
        "00",
        "+1",
        "-1",
        "1.0",
        "1e2",
        "1, 2",
        "1\n",
        "18446744073709551616",
    ] {
        assert!(check(Device, Status::Unavailable(&[field]), NONCE, b"").is_err());
    }
    for delays in [&[][..], &["1", "1"], &["1", "2"]] {
        assert!(check(Device, Status::TooManyRequests(delays), NONCE, b"").is_err());
    }
}

#[test]
fn refusal_cannot_carry_a_challenge_or_reuse_an_ambiguous_nonce() {
    for status in [Status::TooManyRequests(&["1"]), Status::Unavailable(&["1"])] {
        for body in [
            b" ".as_slice(),
            b"{}",
            DEVICE.as_bytes(),
            include_bytes!("../../current/nonce.json"),
        ] {
            assert!(check(Device, status, NONCE, body).is_err());
        }
        for nonces in [&[][..], &[""], &["bad nonce"], &["a", "a"]] {
            assert!(check(Device, status, nonces, b"").is_err());
        }
    }
}

#[test]
fn only_revocation_success_has_an_empty_body() {
    assert_eq!(check(Revoke, Success, NONCE, b"").unwrap(), Empty);
    for request in [Device, Poll, Renew] {
        assert!(check(request, Success, NONCE, b"").is_err());
    }
    assert!(check(Revoke, BadRequest, NONCE, b"").is_err());
    assert!(check(Revoke, Success, &[], b"").is_err());
    assert!(check(Revoke, Success, NONCE, b" ").is_err());
    assert!(check(Revoke, Success, NONCE, b"{}").is_err());
}
```
