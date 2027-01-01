// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic grammar cases and deterministic byte mutations.

use crate::wire;

#[test]
fn literals_numbers_and_separators_must_be_complete() {
    for invalid in [
        "00",
        "-01",
        "+1",
        "1.",
        ".2",
        "1e",
        "-2E--2",
        "4e+",
        "--1",
        "0x10",
        "[01]",
        "nul",
        "True",
        "truefalse",
        "[1 2]",
        "[,]",
        r#"{"a" 0}"#,
        r#"{"a":0,}"#,
        r#"{"a":0 "b":1}"#,
        "{x:1}",
        r#""\x01""#,
        r#""\u123""#,
        r#""\u00XZ""#,
        r#""\ud800\u0041""#,
        r#""\udc00\ud800""#,
        "\u{b}0",
        "/*a*/{}",
    ] {
        assert!(wire::check(invalid.as_bytes()).is_err(), "{invalid}");
    }
    for valid in [
        "{}",
        "[]",
        "false",
        "0",
        "-0",
        "0.5",
        "-0.2e-2",
        "1E+2",
        r#"["\"\\\/\b\f\n\r\t", true ,false, null]"#,
    ] {
        assert!(wire::check(valid.as_bytes()).is_ok(), "{valid}");
    }
}

#[test]
fn every_single_byte_string_obeys_json_escaping_and_utf8() {
    for byte in u8::MIN..=u8::MAX {
        let quoted = [b'"', byte, b'"'];
        let plain = (0x20..=0x7f).contains(&byte) && !matches!(byte, b'"' | b'\\');
        assert_eq!(wire::check(&quoted).is_ok(), plain, "{byte}");
        let escaped = [b'"', b'\\', byte, b'"'];
        assert_eq!(
            wire::check(&escaped).is_ok(),
            br#""\/bfnrt"#.contains(&byte),
            "{byte}"
        );
    }
}

#[test]
fn every_bmp_escape_obeys_the_scalar_boundaries() {
    for unit in u16::MIN..=u16::MAX {
        let quoted = format!(r#""\u{unit:04x}""#);
        let allowed = !matches!(unit, 0xd800..=0xdfff | 0xfdd0..=0xfdef | 0xfffe..=0xffff);
        assert_eq!(wire::check(quoted.as_bytes()).is_ok(), allowed, "{quoted}");
    }
}

#[test]
fn truncation_and_byte_mutations_of_a_nested_message() {
    let source = br#"{"a":[true,null,-0.5e+3,{"b":"\ud83d\ude82"}]}"#;
    assert!(wire::check(source).is_ok());
    for position in 0..source.len() {
        assert!(wire::check(&source[..position]).is_err(), "{position}");
        let mut sample = *source;
        for byte in u8::MIN..=u8::MAX {
            sample[position] = byte;
            let result = wire::check(&sample);
            let forbidden_control = byte < 0x20 && !matches!(byte, b'\r' | b'\n' | b'\t');
            if forbidden_control || !byte.is_ascii() {
                assert!(result.is_err(), "{position} {byte}");
            } else if byte == source[position] {
                assert!(result.is_ok());
            }
        }
    }
}
