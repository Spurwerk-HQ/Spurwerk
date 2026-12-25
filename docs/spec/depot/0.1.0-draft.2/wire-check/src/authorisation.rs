// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Independent checks for synthetic decoded authorisation fields.

#![cfg(test)]

use Shape::{Challenge, Device, Failure, Issued, Revoke, Token};
use Value::{Seconds, Text};

const CLIENTS: [&str; 2] = ["spurwerk-desktop", "spurwerk-headless"];
const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";
const VERIFY: &str = "https://depot.invalid/v0/oauth/verify";

pub(crate) const MAX_BODY_BYTES: usize = 16 * 1024;
const MAX_INVENTORY: usize = 64;
pub(crate) const MAX_OPAQUE: usize = 2048;
const DISPLAY_GROUP: usize = 5;
const MAX_HINT: usize = 64;
pub(crate) const MAX_FIELDS: usize = 5;
pub(crate) const CODE_SECONDS: u64 = 600;
const MAX_POLL: u64 = CODE_SECONDS;
const MAX_ACCESS: u64 = 300;

#[derive(Clone, Copy)]
pub(crate) enum Shape {
    Device,
    Token,
    Revoke,
    Challenge,
    Issued,
    Failure,
}

#[derive(Clone, Copy)]
pub(crate) enum Value<'a> {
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
    pub(crate) fn accepts(self, pairs: &[(&str, Value<'_>)], body_bytes: usize) -> bool {
        if !(1..=MAX_BODY_BYTES).contains(&body_bytes) || pairs.len() > MAX_FIELDS {
            return false;
        }
        let fields = Fields(pairs);
        // Each required name must occur and the exact count leaves no room for extras.
        match self {
            Device => {
                let selected = fields.identifier("inventory", MAX_INVENTORY);
                pairs.len() == 2 && fields.client() && selected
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
fn token_forms_cannot_mix_grants_or_substitute_the_display_field() {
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
