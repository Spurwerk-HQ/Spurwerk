# Separate JSON inputs for the draft.3 proof trial

> **Doc type:** Living spec — isolated comparison for #124. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Proof structure](proof-shape.md) · [Reproduction](comparison-setup.md)

## Scope

Both comparison modes assemble this test module as `src/proof_input.rs`.
Use the protected header and claims as two separate synthetic JSON byte
strings. Check each with the bounded fixture reader before converting
either to a value. A value alone loses duplicate names. After both checks,
apply the same field and request checks as the decoded examples.

Exercise all fifteen request shapes. In the edit example, try each of
thirteen member names across the header, nested public key and claims.
One escaped spelling is valid. A second occurrence, literal or escaped,
must fail even when the last value would restore the expected object.
Also check invalid text, trailing input, swapped parts, extra key material,
changed request fields and unsupported issue times.

The 1 MiB boundary applies separately to these two fixture buffers. The
decoded integer check on `iat` is specific to this trial. Neither check
sets a new wire limit or numeric policy. The tests omit compact transport
decoding, real keys and signature verification. They cannot grant access.

Checked [RFC 9449 §4.3](https://www.rfc-editor.org/rfc/rfc9449.html#section-4.3),
[RFC 7515 §4](https://www.rfc-editor.org/rfc/rfc7515.html#section-4),
[RFC 7517 §4](https://www.rfc-editor.org/rfc/rfc7517.html#section-4),
[RFC 7519 §4](https://www.rfc-editor.org/rfc/rfc7519.html#section-4)
and [RFC 7493 §2.3](https://www.rfc-editor.org/rfc/rfc7493.html#section-2.3)
on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the two synthetic JSON inputs separately before binding them to a request.

use serde_json::Value;

use crate::binding::{self, Request};
use crate::wire;

fn accepts(request: &Request, header: &[u8], claims: &[u8]) -> bool {
    if wire::check(header).is_err() || wire::check(claims).is_err() {
        return false;
    }
    let (Ok(header), Ok(claims)) = (
        serde_json::from_slice(header),
        serde_json::from_slice(claims),
    ) else {
        return false;
    };
    super::matches_fields(request, &header, &claims)
}

fn inputs(request: &Request) -> (String, String) {
    let view = super::sample(request);
    (view["header"].to_string(), view["claims"].to_string())
}

#[test]
fn the_selected_request_controls_both_inputs() {
    let requests = binding::requests();
    for request in requests.values() {
        let (header, claims) = inputs(request);
        assert!(accepts(request, header.as_bytes(), claims.as_bytes()));
        assert!(!accepts(request, claims.as_bytes(), header.as_bytes()));
        for field in ["htm", "htu", "nonce", "ath"] {
            let mut wrong = request.claims();
            wrong[field] = Value::String("different".into());
            assert!(
                !accepts(request, header.as_bytes(), wrong.to_string().as_bytes()),
                "ignored {field}"
            );
        }
        let mut wrong = super::sample(request);
        wrong["header"]["jwk"]["d"] = Value::Null;
        assert!(!accepts(
            request,
            wrong["header"].to_string().as_bytes(),
            claims.as_bytes()
        ));
    }
}

fn check_names(part: &str, names: &[&str], accepts_part: impl Fn(&[u8]) -> bool) {
    let expected: Value = serde_json::from_str(part).expect("original");
    for name in names {
        let original = format!(r#""{name}":"#);
        let mut letters = name.chars();
        let initial = u32::from(letters.next().expect("field name"));
        let escaped = format!(r#""\u{initial:04x}{}":"#, letters.as_str());
        assert_eq!(part.matches(&original).count(), 1);
        assert!(accepts_part(part.replace(&original, &escaped).as_bytes()));
        for duplicate in [&original, &escaped] {
            let changed = part.replace(&original, &format!("{duplicate}null,{original}"));
            let decoded: Value = serde_json::from_str(&changed).expect("fixture object");
            let same_view = decoded == expected;
            assert!(same_view, "unexpected decoded view for {name}");
            assert!(!accepts_part(changed.as_bytes()), "repeated {name}");
        }
    }
}

#[test]
fn repeated_names_are_refused_before_conversion() {
    let request = &binding::requests()["edit"];
    let (header, claims) = inputs(request);
    check_names(
        &header,
        &["typ", "alg", "jwk", "kty", "crv", "x", "y"],
        |bytes| accepts(request, bytes, claims.as_bytes()),
    );
    check_names(
        &claims,
        &["jti", "htm", "htu", "iat", "nonce", "ath"],
        |bytes| accepts(request, header.as_bytes(), bytes),
    );
}

#[test]
fn each_part_must_be_one_complete_object() {
    let request = &binding::requests()["edit"];
    let (header, claims) = inputs(request);
    let view = super::sample(request).to_string();
    for invalid in [
        b"".as_slice(),
        b"null",
        b"[]",
        b"{}",
        b"\xff",
        view.as_bytes(),
    ] {
        assert!(!accepts(request, invalid, claims.as_bytes()));
        assert!(!accepts(request, header.as_bytes(), invalid));
    }
    for suffix in ["{}", " null", "\0"] {
        assert!(!accepts(
            request,
            format!("{header}{suffix}").as_bytes(),
            claims.as_bytes()
        ));
        assert!(!accepts(
            request,
            header.as_bytes(),
            format!("{claims}{suffix}").as_bytes()
        ));
    }
}

#[test]
fn the_claims_reader_rejects_noncharacters_and_unsupported_times() {
    let request = &binding::requests()["edit"];
    let (header, claims) = inputs(request);
    assert_eq!(claims.matches(r#""sample""#).count(), 1);
    for id in [r"\ufdd0", r"\udbff\udfff", "\u{fffe}"] {
        let changed = claims.replace(r#""sample""#, &format!(r#""{id}""#));
        assert!(!accepts(request, header.as_bytes(), changed.as_bytes()));
    }
    let marker = r#""iat":1"#;
    assert_eq!(claims.matches(marker).count(), 1);
    for time in [
        "1.0",
        "1e0",
        "1.00000000000000001",
        "9223372036854775808",
        "-9223372036854775809",
    ] {
        let changed = claims.replace(marker, &format!(r#""iat":{time}"#));
        assert!(!accepts(request, header.as_bytes(), changed.as_bytes()));
    }
}

#[test]
fn enforce_the_fixture_limit_on_each_input_before_conversion() {
    const LIMIT: usize = 1 << 20;
    let request = &binding::requests()["edit"];
    let (header, claims) = inputs(request);
    let mut left = header.as_bytes().to_vec();
    let mut right = claims.as_bytes().to_vec();
    left.resize(LIMIT, b' ');
    right.resize(LIMIT, b' ');
    assert!(accepts(request, &left, &right));
    left.push(b' ');
    right.push(b' ');
    assert!(!accepts(request, &left, claims.as_bytes()));
    assert!(!accepts(request, header.as_bytes(), &right));
}
```
