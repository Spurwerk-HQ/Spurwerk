# Independent Rust trial for decoded record fields

> **Doc type:** Living spec — isolated example for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Reference cases](record-checks.md) · [Conformance](checks.md)

Check a complete opening after an edit and each visible warranty boundary
after decoding. Keep separate configurations independent. The inputs have
already passed structural checks. Use whole micrometres and the four-digit
civil years 0001 to 9999 used by the reference exercise. The calendar follows
[RFC 3339 §5.7 and Appendix C](https://www.rfc-editor.org/rfc/rfc3339.html#section-5.7),
checked on 21 December 2026. A missing boundary supplies no comparison and
does not authorise clearing a stored date.

Five tests passed on Windows x86-64. An additional temporary comparison
used the local calendar's days per month for every year from 1 to 9999.
Trying day numbers 0 through 32 for each month gave 3,959,604 matching
decisions. The test only checks typed values. It cannot validate wire
syntax, rights or persistence and shares no code with Depot.

## Reproduction

On 21 December 2026 @greluc extended the Rust 1.100.1 exception to this
isolated trial. O-76 and the main workspace remain unchanged. Prepare the
[dependency-free scratch package](authorisation-trial.md#reproduction).
Save the following block as `tests/record.rs` in that directory. Run the
format, test, Clippy and documentation commands there. Stop on any error.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Semantic review of decoded synthetic opening and warranty fields.

#![cfg(test)]

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Micrometres(u64);

#[derive(Clone, Copy)]
struct Section {
    height: Micrometres,
    left: Micrometres,
    right: Micrometres,
    width: Micrometres,
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Date {
    year: u16,
    month: u8,
    day: u8,
}

fn opening(sections: &[Section]) -> bool {
    const LIMIT: usize = 64;
    (1..=LIMIT).contains(&sections.len())
        && sections
            .iter()
            .zip(sections.iter().skip(1))
            .all(|(a, b)| a.height < b.height)
        && sections.iter().all(|section| {
            u128::from(section.left.0) + u128::from(section.right.0) == u128::from(section.width.0)
        })
}

impl Date {
    fn exists(self) -> bool {
        if !(1..=9999).contains(&self.year) {
            return false;
        }
        match (self.month, self.day) {
            (1..=12, 1..=28) | (1 | 3..=12, 29 | 30) | (1 | 3 | 5 | 7 | 8 | 10 | 12, 31) => true,
            (2, 29) => {
                let cycle = if self.year.is_multiple_of(100) {
                    400
                } else {
                    4
                };
                self.year.is_multiple_of(cycle)
            }
            _ => false,
        }
    }
}

fn cover(start: Option<Date>, end: Option<Date>) -> bool {
    start.is_none_or(Date::exists)
        && end.is_none_or(Date::exists)
        && start.zip(end).is_none_or(|(first, last)| first <= last)
}

const STRAIGHT: Section = Section {
    height: Micrometres(30_000),
    left: Micrometres(20_000),
    right: Micrometres(20_000),
    width: Micrometres(40_000),
};

const START: Date = Date {
    year: 2026,
    month: 1,
    day: 1,
};

#[test]
fn separate_openings_allow_repeated_heights_but_require_exact_spans() {
    let curve = Section {
        left: Micrometres(24_000),
        right: Micrometres(22_000),
        width: Micrometres(46_000),
        ..STRAIGHT
    };
    for sample in [STRAIGHT, STRAIGHT, STRAIGHT, curve] {
        assert!(opening(&[sample]));
    }
    let wrong = Section {
        height: Micrometres(31_000),
        width: Micrometres(41_000),
        ..STRAIGHT
    };
    assert!(!opening(&[wrong]));
    let precise = Section {
        left: Micrometres(20_001),
        width: Micrometres(40_001),
        ..STRAIGHT
    };
    assert!(opening(&[precise]));
    assert!(!opening(&[precise, wrong]));
}

#[test]
fn a_micrometre_changes_the_order() {
    for (height, expected) in [(29_999, false), (30_000, false), (30_001, true)] {
        let next = Section {
            height: Micrometres(height),
            ..STRAIGHT
        };
        assert_eq!(opening(&[STRAIGHT, next]), expected, "{height}");
    }
}

#[test]
fn check_the_whole_profile_within_the_section_limit() {
    let mut profile = Vec::new();
    assert!(!opening(&profile));
    for level in 0..=64 {
        profile.push(Section {
            height: Micrometres(level),
            ..STRAIGHT
        });
        assert_eq!(opening(&profile), level < 64, "{level}");
    }
    let overflow = Section {
        left: Micrometres(u64::MAX),
        right: Micrometres(1),
        width: Micrometres(0),
        ..STRAIGHT
    };
    assert!(!opening(&[overflow]));
}

#[test]
fn invalid_days_fail_even_when_the_other_endpoint_is_missing() {
    for invalid in [
        Date {
            day: 31,
            month: 2,
            ..START
        },
        Date {
            day: 29,
            month: 2,
            ..START
        },
        Date {
            day: 31,
            month: 9,
            ..START
        },
        Date { day: 0, ..START },
        Date { month: 13, ..START },
        Date { year: 0, ..START },
        Date {
            year: 10_000,
            ..START
        },
    ] {
        assert!(!cover(Some(START), Some(invalid)));
        assert!(!cover(Some(invalid), None));
        assert!(!cover(None, Some(invalid)));
    }
}

#[test]
fn absent_boundaries_are_independent_and_equal_endpoints_are_valid() {
    let before = Date {
        year: 2025,
        month: 12,
        day: 31,
    };
    let leap = Date {
        year: 2028,
        month: 2,
        day: 29,
    };
    assert!(!cover(Some(START), Some(before)));
    for start in [None, Some(START)] {
        for end in [None, Some(START), Some(leap)] {
            assert!(cover(start, end));
        }
    }
    assert!(cover(None, Some(Date { year: 2000, ..leap })));
    assert!(!cover(None, Some(Date { year: 2100, ..leap })));
}
```
