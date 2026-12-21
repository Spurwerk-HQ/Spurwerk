# Independent Rust trial for decoded authorisation messages

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Profile](authorisation.md) · [Schema](authorisation.json) · [Reference cases](authorisation-checks.md)

## Scope

This test-only example checks six shapes independently of the schema engine
and Depot source. The caller selects the expected shape, retains every decoded
name and supplies the original body size. Sizes in the cases are independent
synthetic inputs. The example uses one exact verification URI at a reserved
test origin. A different HTTPS host may pass structural validation but cannot
pass that origin check.

Use only inert in-memory pairs. The field kinds cover strings and whole seconds.
There is no byte parser, service, key, credential store or network access.
The example checks the current bearer draft. It cannot validate DPoP or
replace the independent release validators, raw decoding, transport checks
or tests between products. Never use these markers to authenticate.

## Reproduction

On 21 December 2026 @greluc allowed Rust 1.100.1 for this isolated trial
only. O-76 and the main workspace remain unchanged. The example has no
external dependencies. In a fresh scratch directory outside both repositories
save the TOML block as `Cargo.toml`, the Rust block as `src/lib.rs` and the
lock block as `Cargo.lock`. Use the approved temporary directory for build
outputs. Stop on any failure.

```text
cargo +1.100.1 fmt --check
cargo +1.100.1 test --locked --offline
cargo +1.100.1 clippy --locked --offline --all-targets -- -D warnings
cargo +1.100.1 doc --locked --offline --no-deps
```

All six tests passed on Windows x86-64. PowerShell 7.7.1 checked the same
numeric expectations with the [schema](authorisation.json). Vary challenge
expiry and polling interval separately over 0 through 601, then access expiry
over 0 through 301. Both checks agreed on all 1,506 cases. Four separate
changes failed as expected. They accepted a different origin, allowed a
duplicate revocation field, raised the access limit by one second or raised
the body limit by one byte. The original passed again.
The display check accepts two groups of five letters or digits. The
[reference cases](authorisation-checks.md) and this trial both reject
eight incorrect displays, including a short code and a misplaced separator.

## Manifest

```toml
[package]
name = "spwk-authorisation-trial"
version = "0.0.0"
edition = "2024"
publish = false
license = "MIT OR Apache-2.0"

[workspace]
resolver = "3"

[lints]
workspace = true

[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"
unreachable_pub = "warn"
unnameable_types = "warn"
missing_debug_implementations = "warn"
unused_qualifications = "warn"
elided_lifetimes_in_paths = "warn"
let_underscore_drop = "warn"
non_ascii_idents = "warn"
unused_crate_dependencies = "warn"

[workspace.lints.rustdoc]
missing_crate_level_docs = "warn"
unescaped_backticks = "warn"

[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
todo = "warn"
unimplemented = "warn"
unreachable = "warn"
indexing_slicing = "warn"
dbg_macro = "warn"
print_stdout = "warn"
print_stderr = "warn"
allow_attributes_without_reason = "warn"
wildcard_enum_match_arm = "warn"
let_underscore_must_use = "warn"
map_err_ignore = "warn"
unused_result_ok = "warn"
exit = "warn"
string_slice = "warn"
iter_over_hash_type = "warn"
float_cmp_const = "warn"
lossy_float_literal = "warn"
clone_on_ref_ptr = "warn"
rc_mutex = "warn"
mutex_atomic = "warn"
mutex_integer = "warn"
mod_module_files = "warn"
```

## Source

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Independent checks for synthetic decoded authorisation fields.

#![cfg(test)]

use Shape::{Challenge, Device, Failure, Issued, Revoke, Token};
use Value::{Seconds, Text};

const CLIENTS: [&str; 2] = ["spurwerk-desktop", "spurwerk-headless"];
const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";
const VERIFY: &str = "https://depot.invalid/v0/oauth/verify";

const MAX_BODY_BYTES: usize = 16 * 1024;
const MAX_INVENTORY: usize = 64;
const MAX_OPAQUE: usize = 2048;
const DISPLAY_GROUP: usize = 5;
const MAX_HINT: usize = 64;
const MAX_FIELDS: usize = 5;
const CODE_SECONDS: u64 = 600;
const MAX_POLL: u64 = CODE_SECONDS;
const MAX_ACCESS: u64 = 300;

#[derive(Clone, Copy)]
enum Shape {
    Device,
    Token,
    Revoke,
    Challenge,
    Issued,
    Failure,
}

#[derive(Clone, Copy)]
enum Value<'a> {
    Text(&'a str),
    Seconds(u64),
}

struct Fields<'a>(&'a [(&'a str, Value<'a>)]);

impl<'a> Fields<'a> {
    fn get(&self, name: &str) -> Option<Value<'a>> {
        self.0
            .iter()
            .find_map(|&(key, value)| (key == name).then_some(value))
    }

    fn text(&self, name: &str) -> Option<&'a str> {
        match self.get(name)? {
            Text(value) => Some(value),
            Seconds(_) => None,
        }
    }

    fn identifier(&self, name: &str, max: usize) -> bool {
        self.text(name).is_some_and(|s| {
            (1..=max).contains(&s.len())
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
    }

    fn client(&self) -> bool {
        matches!(
            self.text("client_id"),
            Some("spurwerk-desktop" | "spurwerk-headless")
        )
    }

    fn challenge(&self) -> bool {
        let interval = match self.get("interval") {
            None => self.0.len() == 4,
            Some(Seconds(1..=MAX_POLL)) => self.0.len() == 5,
            Some(_) => false,
        };
        interval
            && self.identifier("device_code", MAX_OPAQUE)
            && self.text("user_code").is_some_and(|s| {
                s.split_once('-').is_some_and(|(first, second)| {
                    [first, second].iter().all(|group| {
                        group.len() == DISPLAY_GROUP
                            && group
                                .bytes()
                                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                    })
                })
            })
            && self.text("verification_uri") == Some(VERIFY)
            && matches!(self.get("expires_in"), Some(Seconds(CODE_SECONDS)))
    }

    fn revocation(&self) -> bool {
        let hint = match self.get("token_type_hint") {
            None => self.0.len() == 2,
            Some(Text(value)) => {
                self.0.len() == 3 && (1..=MAX_HINT).contains(&value.chars().count())
            }
            Some(Seconds(_)) => false,
        };
        hint && self.client() && self.identifier("token", MAX_OPAQUE)
    }
}

impl Shape {
    fn accepts(self, pairs: &[(&str, Value<'_>)], body_bytes: usize) -> bool {
        if !(1..=MAX_BODY_BYTES).contains(&body_bytes) || pairs.len() > MAX_FIELDS {
            return false;
        }
        let fields = Fields(pairs);
        // Each required name must occur and the exact count leaves no room for extras.
        match self {
            Device => {
                pairs.len() == 2 && fields.client() && fields.identifier("inventory", MAX_INVENTORY)
            }
            Token => {
                pairs.len() == 3
                    && fields.client()
                    && match fields.text("grant_type") {
                        Some(DEVICE_GRANT) => fields.identifier("device_code", MAX_OPAQUE),
                        Some("refresh_token") => fields.identifier("refresh_token", MAX_OPAQUE),
                        _ => false,
                    }
            }
            Revoke => fields.revocation(),
            Challenge => fields.challenge(),
            Issued => {
                pairs.len() == 4
                    && fields.identifier("access_token", MAX_OPAQUE)
                    && fields.identifier("refresh_token", MAX_OPAQUE)
                    && fields.text("token_type") == Some("Bearer")
                    && matches!(fields.get("expires_in"), Some(Seconds(1..=MAX_ACCESS)))
            }
            Failure => {
                pairs.len() == 1
                    && matches!(
                        fields.text("error"),
                        Some(
                            "invalid_request"
                                | "invalid_client"
                                | "unauthorized_client"
                                | "invalid_grant"
                                | "unsupported_grant_type"
                                | "invalid_scope"
                                | "authorization_pending"
                                | "slow_down"
                                | "access_denied"
                                | "expired_token"
                        )
                    )
            }
        }
    }
}

#[test]
fn device_requests_require_unique_fields_and_a_bounded_body() {
    for client in CLIENTS {
        let id = ("client_id", Text(client));
        let inventory = ("inventory", Text("rail_1"));
        assert!(Device.accepts(&[inventory, id], 16_384));
        assert!(!Device.accepts(&[id, inventory], 16_385));
        assert!(!Device.accepts(&[id, id, inventory], 80));
        assert!(!Device.accepts(&[id, id], 80));
        assert!(!Device.accepts(&[id, ("inventory", Text(&"x".repeat(65)))], 80));
        assert!(!Device.accepts(&[("client_id", Text("unknown")), inventory], 80));
    }
}

#[test]
fn token_forms_cannot_mix_grants_or_substitute_the_display_code() {
    for client in CLIENTS {
        let id = ("client_id", Text(client));
        let poll = ("grant_type", Text(DEVICE_GRANT));
        let renew = ("grant_type", Text("refresh_token"));
        let private = ("device_code", Text("synthetic"));
        let refresh = ("refresh_token", Text("renewal"));
        assert!(Token.accepts(&[private, id, poll], 120));
        assert!(Token.accepts(&[id, renew, refresh], 100));
        assert!(!Token.accepts(&[id, poll, refresh], 120));
        assert!(!Token.accepts(&[id, renew, private], 100));
        assert!(!Token.accepts(&[id, poll, ("user_code", Text("ABCDE-FGHJK"))], 120));
        assert!(!Token.accepts(&[id, renew, refresh, private], 160));
        assert!(Revoke.accepts(&[id, ("token", Text("marker"))], 80));
        assert!(!Revoke.accepts(&[id, refresh], 80));
    }
}

#[test]
fn challenge_must_use_the_confirmed_verification_address() {
    let code = ("device_code", Text("synthetic"));
    let display = ("user_code", Text("ABCDE-FGHJK"));
    let expiry = ("expires_in", Seconds(600));
    let uri = ("verification_uri", Text(VERIFY));
    assert!(Challenge.accepts(&[code, display, expiry, uri], 200));
    for invalid in [
        "ABCDE-FGHJ",
        "ABCDE-FGHJKL",
        "ABCDEFGHIJ",
        "ABCD-EFGHJK",
        "ABCDE--FGHJ",
        "ABCDE-fghjk",
        "ABCDE-FGHJ\n",
        "ABCDE-FGHJÄ",
    ] {
        let wrong = ("user_code", Text(invalid));
        assert!(
            !Challenge.accepts(&[code, wrong, expiry, uri], 200),
            "{invalid:?}"
        );
    }
    for url in [
        "https://other.invalid/v0/oauth/verify",
        "https://depot.invalid:8443/v0/oauth/verify",
        "https://user@depot.invalid/v0/oauth/verify",
        "https://depot.invalid/v0/oauth/verify?extra",
        "https://depot.invalid/v0/oauth/verify#extra",
    ] {
        let other = ("verification_uri", Text(url));
        assert!(!Challenge.accepts(&[code, display, expiry, other], 200));
    }
    for seconds in 0..=601 {
        let period = ("expires_in", Seconds(seconds));
        assert_eq!(
            Challenge.accepts(&[code, display, period, uri], 200),
            seconds == 600
        );
        let interval = ("interval", Seconds(seconds));
        assert_eq!(
            Challenge.accepts(&[code, display, expiry, uri, interval], 200),
            (1..=600).contains(&seconds)
        );
    }
    assert!(!Challenge.accepts(&[code, display, expiry, uri, display], 200));
}

#[test]
fn a_reply_needs_the_expected_credential_types_and_deadline() {
    let access = ("access_token", Text("synthetic"));
    let refresh = ("refresh_token", Text("renewal"));
    let kind = ("token_type", Text("Bearer"));
    for seconds in 0..=301 {
        let expiry = ("expires_in", Seconds(seconds));
        assert_eq!(
            Issued.accepts(&[access, refresh, kind, expiry], 100),
            (1..=300).contains(&seconds)
        );
    }
    assert!(!Issued.accepts(&[access, refresh, kind, ("expires_in", Text("300"))], 100));
    assert!(!Issued.accepts(
        &[access, refresh, kind, ("expires_in", Seconds(u64::MAX))],
        100
    ));
}

#[test]
fn error_fields_are_closed() {
    let error = ("error", Text("slow_down"));
    assert!(Failure.accepts(&[error], 30));
    assert!(!Failure.accepts(&[("error", Text("unknown"))], 30));
    assert!(!Failure.accepts(&[error, ("detail", Text("extra"))], 64));
}

#[test]
fn revocation_requires_bounded_text_even_with_a_hint() {
    let client = ("client_id", Text("spurwerk-headless"));
    let token_text = "x".repeat(2048);
    let token = ("token", Text(&token_text));
    let hint = "ä".repeat(64);
    assert!(Revoke.accepts(&[client, token, ("token_type_hint", Text(&hint))], 3072));
    for invalid in ["", " ", "bad\n", &"x".repeat(2049)] {
        assert!(!Revoke.accepts(&[client, ("token", Text(invalid))], 3072));
    }
    assert!(!Revoke.accepts(
        &[client, token, ("token_type_hint", Text(&"x".repeat(65)))],
        3072
    ));
    assert!(!Revoke.accepts(&[client, token, token], 6144));
    assert!(!Revoke.accepts(&[client, token, ("token_type_hint", Seconds(1))], 3072));
    assert!(!Revoke.accepts(&[client, token], 0));
}
```

## Lock

```toml
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "spwk-authorisation-trial"
version = "0.0.0"
```
