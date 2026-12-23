// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact decimal scaling for synthetic draft.2 values.

const WHOLE_DIGITS: usize = 9;
const FRACTION_DIGITS: usize = 3;

pub(super) fn thousandths(value: &str) -> Option<u64> {
    let (whole, fraction) = match value.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (value, ""),
    };
    if whole.is_empty()
        || whole.len() > WHOLE_DIGITS
        || (whole.len() > 1 && whole.starts_with('0'))
        || fraction.len() > FRACTION_DIGITS
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let units = whole.parse::<u64>().ok()?;
    let mut digits = fraction.bytes();
    let mut scaled = units;
    for _ in 0..FRACTION_DIGITS {
        scaled = scaled * 10 + u64::from(digits.next().unwrap_or(b'0') - b'0');
    }
    Some(scaled)
}

#[test]
fn keep_all_three_decimal_places_without_rounding() {
    for (number, expected) in [
        ("0", 0),
        ("0.001", 1),
        ("1", 1_000),
        ("1.2", 1_200),
        ("1.20", 1_200),
        ("999999999.999", 999_999_999_999),
    ] {
        assert_eq!(thousandths(number), Some(expected), "{number}");
    }
    for invalid in [
        "",
        ".1",
        "1.",
        "1.2.3",
        "01",
        "00.1",
        "1e2",
        "+2",
        "-1",
        "1,2",
        "1000000000",
        "1.0000",
        "1.2\n",
        "1\u{0660}",
    ] {
        assert_eq!(thousandths(invalid), None, "{invalid:?}");
    }
}
