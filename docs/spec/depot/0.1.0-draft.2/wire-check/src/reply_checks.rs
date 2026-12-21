// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic device replies, including the actual wire size and escaped names.

use crate::reply::{self, Expected};

const CHALLENGE: &str = concat!(
    r#"{"device_code":"synthetic","user_code":"ABCDE-FGHJK","expires_in":600,"#,
    r#""verification_uri":"https://depot.invalid/v0/oauth/verify"}"#,
);
const ISSUED: &str = concat!(
    r#"{"access_token":"synthetic","refresh_token":"renewal","#,
    r#""token_type":"Bearer","expires_in":300}"#,
);
const FAILURE: &str = r#"{"error":"authorization_pending"}"#;

#[test]
fn the_operation_selects_the_reply_shape_before_decoding() {
    for (expected, good) in [
        (Expected::Challenge, CHALLENGE),
        (Expected::Issued, ISSUED),
        (Expected::Failure, FAILURE),
    ] {
        for sample in [CHALLENGE, ISSUED, FAILURE] {
            assert_eq!(
                reply::check(expected, sample.as_bytes()).is_ok(),
                sample == good
            );
        }
        let mut bytes = good.as_bytes().to_vec();
        bytes.resize(16_384, b' ');
        assert!(reply::check(expected, &bytes).is_ok());
        bytes.push(b' ');
        assert!(matches!(
            reply::check(expected, &bytes),
            Err(reply::Refusal::Size)
        ));
        bytes[0] = 0xff;
        assert!(matches!(
            reply::check(expected, &bytes),
            Err(reply::Refusal::Size)
        ));
    }
}

#[test]
fn reject_duplicate_fields_before_an_ordinary_map_can_collapse_them() {
    for (kind, body) in [
        (
            Expected::Failure,
            r#"{"error":"unknown","err\u006fr":"slow_down"}"#.to_owned(),
        ),
        (
            Expected::Issued,
            ISSUED.replace("300", r#"900,"expires_in":300"#),
        ),
        (
            Expected::Challenge,
            CHALLENGE.replace("600", r#"0,"expires\u005fin":600"#),
        ),
    ] {
        assert!(matches!(
            reply::check(kind, body.as_bytes()),
            Err(reply::Refusal::Envelope)
        ));
    }
}

#[test]
fn compare_the_decoded_verification_address_to_the_whole_confirmed_destination() {
    let escaped = CHALLENGE.replace("depot.invalid", r"depot\u002einvalid");
    assert!(reply::check(Expected::Challenge, escaped.as_bytes()).is_ok());
    for destination in [
        "other.invalid",
        "depot.invalid:8443",
        "user@depot.invalid",
        "depot.invalid.example",
        "depot.invalid/path",
        "depot.invalid?query",
        "depot.invalid#fragment",
        r"depot.invalid\u0000",
    ] {
        let other = CHALLENGE.replace("depot.invalid", destination);
        assert!(reply::check(Expected::Challenge, other.as_bytes()).is_err());
    }
}

#[test]
fn the_flat_reply_budget_precedes_materialisation() {
    for body in [
        r#"{"error":{"name":"slow_down"}}"#,
        r#"{"error":["slow_down"]}"#,
        r#"{"a":1,"b":2,"c":3,"d":4,"e":5,"f":6}"#,
    ] {
        assert!(matches!(
            reply::check(Expected::Failure, body.as_bytes()),
            Err(reply::Refusal::Envelope)
        ));
    }
    for body in ["0", "null", r#""error""#, "[]", "true", "{}"] {
        assert!(reply::check(Expected::Failure, body.as_bytes()).is_err());
    }
}

#[test]
fn the_flat_reader_rejects_malformed_and_trailing_bytes() {
    for invalid in [
        br#"{"error":"slow_down"} {}"#.as_slice(),
        br#"{"err\uFFFFor":"slow_down"}"#,
        br#"{"error":"\uD83F\uDFFE"}"#,
        br#"{"error":"\uD800"}"#,
        b"{\"error\":\"\xff\"}",
        br#"{"error":"slow_down""#,
        br#"{"error":"slow_down",}"#,
        br#"{"error":"slow_down","oversized_field_name":1}"#,
    ] {
        assert!(matches!(
            reply::check(Expected::Failure, invalid),
            Err(reply::Refusal::Envelope)
        ));
    }
    let failure = br#"{"err\u006fr":"slow\u005fdown"}"#;
    assert!(reply::check(Expected::Failure, failure).is_ok());
}

#[test]
fn no_reply_can_add_or_replace_a_required_field() {
    for (kind, body) in [
        (
            Expected::Failure,
            FAILURE.replace('}', r#","detail":"extra"}"#),
        ),
        (Expected::Issued, ISSUED.replace("Bearer", "other")),
        (Expected::Issued, ISSUED.replace("refresh_token", "extra")),
        (Expected::Issued, ISSUED.replace("renewal", "")),
        (
            Expected::Challenge,
            CHALLENGE.replace("synthetic", "bad value"),
        ),
        (
            Expected::Challenge,
            CHALLENGE.replace("device_code", "extra"),
        ),
    ] {
        assert!(matches!(
            reply::check(kind, body.as_bytes()),
            Err(reply::Refusal::Fields)
        ));
    }
}

#[test]
fn credential_lengths_apply_to_decoded_symbols() {
    for (kind, sample) in [(Expected::Challenge, CHALLENGE), (Expected::Issued, ISSUED)] {
        for length in [0, 1, 2048, 2049] {
            let body = sample.replace("synthetic", &r"\u0061".repeat(length));
            let result = reply::check(kind, body.as_bytes());
            match length {
                0 => assert!(matches!(result, Err(reply::Refusal::Fields))),
                2049 => assert!(matches!(result, Err(reply::Refusal::Envelope))),
                _ => assert!(result.is_ok()),
            }
        }
    }
}

#[test]
fn expiry_is_exact_even_when_a_float_would_round_to_the_limit() {
    for seconds in [
        "0",
        "301",
        "0300",
        "+300",
        "-1",
        "300.00000000000000001",
        r#""300""#,
        "null",
        "true",
        "[300]",
    ] {
        let changed = ISSUED.replace("300", seconds);
        assert!(
            reply::check(Expected::Issued, changed.as_bytes()).is_err(),
            "{seconds}"
        );
    }
}

#[test]
fn seconds_reject_decimal_points_and_exponents() {
    for (kind, body) in [
        (Expected::Issued, ISSUED.replace("300", "300.0")),
        (Expected::Issued, ISSUED.replace("300", "3e2")),
        (Expected::Challenge, CHALLENGE.replace("600", "600.0")),
        (Expected::Challenge, CHALLENGE.replace("600", "6E+2")),
        (
            Expected::Challenge,
            CHALLENGE.replace("600", r#"600,"interval":5.0"#),
        ),
        (
            Expected::Challenge,
            CHALLENGE.replace("600", r#"600,"interval":5e0"#),
        ),
    ] {
        assert!(matches!(
            reply::check(kind, body.as_bytes()),
            Err(reply::Refusal::Envelope)
        ));
    }
}

#[test]
fn the_original_bytes_preserve_each_duration_boundary() {
    for seconds in 0..=601 {
        let challenge = CHALLENGE.replace("600", &seconds.to_string());
        assert_eq!(
            reply::check(Expected::Challenge, challenge.as_bytes()).is_ok(),
            seconds == 600
        );
        let poll = CHALLENGE.replace("600", &format!(r#"600,"interval":{seconds}"#));
        assert_eq!(
            reply::check(Expected::Challenge, poll.as_bytes()).is_ok(),
            (1..=600).contains(&seconds)
        );
    }
    for seconds in 0..=301 {
        let issued = ISSUED.replace("300", &seconds.to_string());
        assert_eq!(
            reply::check(Expected::Issued, issued.as_bytes()).is_ok(),
            (1..=300).contains(&seconds)
        );
    }
}
