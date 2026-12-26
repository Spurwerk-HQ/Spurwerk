// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a language writes numbers and dates.

use serde::Deserialize;

use crate::value::Date;
use crate::value::Number;

const DIGITS_PER_GROUP: usize = 3;
/// The minus sign of typeset text.
const MINUS: char = '\u{2212}';

/// How a language writes numbers and dates, as its manifest says.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Conventions {
    /// Between the whole part and the decimals.
    pub decimal_separator: String,
    /// Between groups of three digits; empty for none.
    pub group_separator: String,
    /// A date, in which `yyyy`, `MM` and `dd` stand for year, month and day.
    pub date: String,
}

impl Conventions {
    /// Writes a number.
    #[must_use]
    pub fn format_number(&self, number: Number) -> String {
        self.localise_digits(&format!("{:.*}", number.decimals, number.value))
    }

    /// Writes a number with at most `decimals` decimals and no needless zeros.
    #[must_use]
    pub fn format_shortest(&self, number: Number) -> String {
        let text = format!("{:.*}", number.decimals, number.value);
        let short = match text.split_once('.') {
            Some(_) => text.trim_end_matches('0').trim_end_matches('.'),
            None => &text,
        };
        self.localise_digits(if short == "-0" { "0" } else { short })
    }

    /// Reads a number as people of this language write it. A comma or a full stop that cannot
    /// part groups of digits is taken for the decimal separator, whatever the language.
    #[must_use]
    pub fn read_number(&self, text: &str) -> Option<f64> {
        let text = text.trim().replace(MINUS, "-");
        let (sign, digits) = match text.strip_prefix('-') {
            Some(digits) => (-1.0, digits),
            None => (1.0, text.as_str()),
        };
        let (whole, decimals) = match digits.split_once(&self.decimal_separator) {
            Some((whole, decimals)) => (whole, Some(decimals)),
            None => (digits, None),
        };
        let plain = if self.is_grouped(whole) {
            whole.replace(&self.group_separator, "")
        } else {
            whole.replace(',', ".")
        };
        let plain = match decimals {
            Some(decimals) => format!("{plain}.{decimals}"),
            None => plain,
        };
        let is_plain = plain.chars().all(|one| one.is_ascii_digit() || one == '.');
        if !is_plain {
            return None;
        }
        plain.parse().ok().map(|value: f64| sign * value)
    }

    /// Whether `whole` is in groups of three digits with this language's separator.
    fn is_grouped(&self, whole: &str) -> bool {
        if self.group_separator.is_empty() {
            return false;
        }
        let mut groups = whole.split(&self.group_separator);
        let first = groups.next().unwrap_or_default();
        let mut others = groups.peekable();
        (1..=DIGITS_PER_GROUP).contains(&first.len())
            && others.peek().is_some()
            && others.all(|group| group.len() == DIGITS_PER_GROUP)
    }

    /// Writes a date.
    #[must_use]
    pub fn format_date(&self, date: Date) -> String {
        self.date
            .replace("yyyy", &format!("{:04}", date.year))
            .replace("MM", &format!("{:02}", date.month))
            .replace("dd", &format!("{:02}", date.day))
    }

    /// Rewrites a number in the form `-1234.5` with this language's separators.
    #[must_use]
    pub fn localise_digits(&self, plain: &str) -> String {
        let (sign, digits) = match plain.strip_prefix('-') {
            Some(digits) => ("-", digits),
            None => ("", plain),
        };
        let (whole, decimals) = match digits.split_once('.') {
            Some((whole, decimals)) => (whole, Some(decimals)),
            None => (digits, None),
        };
        let mut text = sign.to_owned();
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index).is_multiple_of(DIGITS_PER_GROUP) {
                text.push_str(&self.group_separator);
            }
            text.push(digit);
        }
        if let Some(decimals) = decimals {
            text.push_str(&self.decimal_separator);
            text.push_str(decimals);
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn german() -> Conventions {
        Conventions {
            decimal_separator: ",".to_owned(),
            group_separator: ".".to_owned(),
            date: "dd.MM.yyyy".to_owned(),
        }
    }

    #[test]
    fn groups_digits_and_places_the_separators() {
        let cases = [
            (0.0, 0, "0"),
            (999.0, 0, "999"),
            (1000.0, 0, "1.000"),
            (-1_234_567.891, 2, "-1.234.567,89"),
            (16.5, 1, "16,5"),
        ];
        for (value, decimals, expected) in cases {
            let number = Number { value, decimals };
            assert_eq!(german().format_number(number), expected);
        }
    }

    #[test]
    fn writes_no_needless_zeros() {
        let cases = [
            (16.50, "16,5"),
            (1000.0, "1.000"),
            (-0.001, "0"),
            (0.1 + 0.2, "0,3"),
        ];
        for (value, expected) in cases {
            let number = Number { value, decimals: 2 };
            assert_eq!(german().format_shortest(number), expected);
        }
    }

    #[test]
    fn reads_numbers_forgivingly() {
        let cases = [
            ("25,4", Some(25.4)),
            ("25.4", Some(25.4)),
            (" 1.234,5 ", Some(1234.5)),
            ("1.234", Some(1234.0)),
            ("\u{2212}3", Some(-3.0)),
            ("-,5", Some(-0.5)),
            ("", None),
            ("-", None),
            (",", None),
            ("1,2,3", None),
            ("1e3", None),
            ("inf", None),
            ("12 mm", None),
        ];
        for (text, expected) in cases {
            assert_eq!(german().read_number(text), expected, "{text}");
        }
    }

    #[test]
    fn writes_dates_by_the_pattern() {
        let date = Date {
            year: 2026,
            month: 3,
            day: 7,
        };
        assert_eq!(german().format_date(date), "07.03.2026");
    }
}
