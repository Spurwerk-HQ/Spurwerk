// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Boundaries of the raw message checks, independent of record shape.

use crate::wire;

fn require_policy_error(body: &[u8]) {
    let refusal = wire::check(body).expect_err("unexpected acceptance");
    assert!(
        refusal.is_data(),
        "expected a policy refusal, got {refusal}"
    );
}

#[test]
fn the_body_limit_counts_bytes_before_decoding() {
    const LIMIT: usize = 1_048_576;
    let mut body = "\"\u{1f682}\"".as_bytes().to_vec();
    body.resize(LIMIT, b' ');
    assert!(wire::check(&body).is_ok());
    body.push(b' ');
    require_policy_error(&body);
    body[0] = 0xff;
    require_policy_error(&body);
}

#[test]
fn nesting_counts_containers_on_one_path() {
    let full = format!(
        "{}[null,true,false,42]{}",
        r#"{"k":"#.repeat(15),
        "}".repeat(15)
    );
    assert!(wire::check(full.as_bytes()).is_ok());
    require_policy_error(format!("[{full}]").as_bytes());
    let siblings = format!("[{}]", "[0],".repeat(32).trim_end_matches(','));
    assert!(wire::check(siblings.as_bytes()).is_ok());
}

#[test]
fn the_widest_synthetic_groups_bound_each_container() {
    fn object(count: usize) -> String {
        let names = (0..count)
            .map(|key| format!(r#""{key}":0"#))
            .collect::<Vec<_>>();
        format!("{{{}}}", names.join(","))
    }
    fn array(count: usize) -> String {
        format!(
            "[{}]",
            std::iter::repeat_n("0", count)
                .collect::<Vec<_>>()
                .join(",")
        )
    }
    for (valid, excessive) in [(object(26), object(27)), (array(128), array(129))] {
        assert!(wire::check(valid.as_bytes()).is_ok());
        require_policy_error(excessive.as_bytes());
        let siblings = format!("[{valid},{valid}]");
        assert!(wire::check(siblings.as_bytes()).is_ok());
    }
}

#[test]
fn member_names_are_unique_after_unescaping_within_one_object() {
    for body in [
        r#"{"amount":1,"amount":2}"#,
        r#"{"p":[{"amount":1,"\u0061mount":2}]}"#,
        r#"{"\ud83d\ude82":0,"\ud83d\uDE82":1}"#,
    ] {
        require_policy_error(body.as_bytes());
    }
    let train = format!(r#"{{"{}":0,"\ud83d\ude82":1}}"#, '\u{1f682}');
    require_policy_error(train.as_bytes());
    let separate = br#"[{"a":1,"A":2},{"a":3},{"e\u0301":4,"\u00e9":5}]"#;
    assert!(wire::check(separate).is_ok());
}

#[test]
fn decoded_names_and_strings_exclude_all_noncharacters() {
    for code in (0xfdd0..=0xfdef).chain((0..=16).flat_map(|plane| {
        let last = (plane << 16) + 0xffff;
        [last - 1, last]
    })) {
        let scalar = char::from_u32(code).expect("noncharacter scalar");
        for body in [format!(r#"{{"{scalar}":0}}"#), format!(r#"["{scalar}"]"#)] {
            require_policy_error(body.as_bytes());
        }
    }
    for body in [r#"{"\ufdd0":1}"#, r#"["\uffff"]"#, r#"["\ud83f\udffe"]"#] {
        assert!(wire::check(body.as_bytes()).is_err(), "{body}");
    }
    assert!(wire::check(br#"["\ufdcf","\ufdf0","\udbff\udffd","\ud83d\ude82"]"#).is_ok());
}

#[test]
fn rounding_at_the_binary64_boundary_matches_direct_conversion() {
    for number in ["179769313486231581e291", "17976931348623158e292"] {
        let expected = number
            .parse::<f64>()
            .expect("valid number syntax")
            .is_finite();
        assert_eq!(wire::check(number.as_bytes()).is_ok(), expected, "{number}");
    }
}

#[test]
fn require_one_complete_utf8_value_with_finite_numbers() {
    for body in [
        b"".as_slice(),
        b"[] {}",
        b"[0,]",
        b"\"\xff\"",
        br#"{"\ud800":1}"#,
        br#"["\udfff"]"#,
        b"[NaN]",
        b"[1e9999]",
    ] {
        assert!(wire::check(body).is_err(), "{body:?}");
    }
    assert!(wire::check(b" \r\n[-1,0,1.25,2e5] \t").is_ok());
}
