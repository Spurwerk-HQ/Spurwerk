// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a language writes numbers and dates.

use serde::Deserialize;

use crate::value::Date;
use crate::value::Number;

const DIGITS_PER_GROUP: usize = 3;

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

    /// Writes a date.
    #[must_use]
    pub fn format_date(&self, date: Date) -> String {
        self.date
            .replace("yyyy", &format!("{:04}", date.year))
            .replace("MM", &format!("{:02}", date.month))
            .replace("dd", &format!("{:02}", date.day))
    }

    /// Rewrites a number in the form `-1234.5` with this language's separators.
    pub(crate) fn localise_digits(&self, plain: &str) -> String {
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
    fn writes_dates_by_the_pattern() {
        let date = Date {
            year: 2026,
            month: 3,
            day: 7,
        };
        assert_eq!(german().format_date(date), "07.03.2026");
    }
}
