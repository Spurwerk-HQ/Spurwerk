// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Amounts as people and price lists write them.

use crate::amount::Amount;
use crate::currency::Currency;

/// The digits between two separators of thousands.
const DIGITS_PER_GROUP: usize = 3;
const DASHES: [char; 3] = ['-', '\u{2013}', '\u{2014}'];

/// What stands before the decimal places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DecimalSign {
    /// A point, as in `1,234.50`.
    Point,
    /// A comma, as in `1.234,50`.
    Comma,
}

/// An amount with the currency that stands beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrittenAmount {
    /// How much.
    pub amount: Amount,
    /// Of what, where a code or an unmistakable sign says so.
    pub currency: Option<Currency>,
}

impl DecimalSign {
    /// Both signs.
    pub const ALL: [Self; 2] = [Self::Point, Self::Comma];

    const fn as_char(self) -> char {
        match self {
            Self::Point => '.',
            Self::Comma => ',',
        }
    }

    const fn separates_thousands(self, sign: char) -> bool {
        match (self, sign) {
            (Self::Point, ',') | (Self::Comma, '.') => true,
            (_, sign) => matches!(sign, ' ' | '\u{a0}' | '\u{202f}' | '\'' | '\u{2019}'),
        }
    }

    /// Reads an amount such as `1.234,50 €`, `EUR 12.5` or `12,-`.
    ///
    /// Thousands may be separated, and a currency may stand on either side.
    #[must_use]
    pub fn read(self, text: &str) -> Option<WrittenAmount> {
        let text = text.trim();
        let digits = text.trim_start_matches(is_word);
        let before = text.strip_suffix(digits)?;
        // The point of an abbreviation such as "Fr. 5" is no decimal sign.
        let digits = match digits.strip_prefix('.') {
            Some(rest) if rest.starts_with(char::is_whitespace) => rest.trim_start(),
            Some(_) | None => digits,
        };
        let number = digits.trim_end_matches(is_word);
        let after = digits.strip_prefix(number)?;
        let currencies = [before, after].map(currency);
        let currency = match currencies {
            [Some(one), Some(other)] if one != other => return None,
            [one, other] => one.or(other),
        };
        let amount = self.amount(number)?;
        Some(WrittenAmount { amount, currency })
    }

    fn amount(self, number: &str) -> Option<Amount> {
        let sign = self.as_char();
        let whole = number.trim_end_matches(DASHES);
        if whole.len() < number.len() {
            return Amount::from_decimal(&self.ungrouped(whole.strip_suffix(sign)?)?);
        }
        let Some((whole, part)) = number.split_once(sign) else {
            return Amount::from_decimal(&self.ungrouped(number)?);
        };
        Amount::from_decimal(&format!("{}.{part}", self.ungrouped(whole)?))
    }

    /// `whole` without what separates its thousands.
    fn ungrouped(self, whole: &str) -> Option<String> {
        let mut groups = whole.split(|sign| self.separates_thousands(sign));
        let first = groups.next()?;
        let rest: Vec<_> = groups.collect();
        let is_grouped = rest.is_empty()
            || ((1..=DIGITS_PER_GROUP).contains(&first.len())
                && rest.iter().all(|group| group.len() == DIGITS_PER_GROUP));
        is_grouped.then(|| [first].into_iter().chain(rest).collect())
    }
}

/// Whether `sign` belongs to a word or sign beside an amount.
fn is_word(sign: char) -> bool {
    sign.is_alphabetic() || sign.is_whitespace() || matches!(sign, '€' | '$' | '£' | '¥')
}

fn currency(word: &str) -> Option<Currency> {
    match word.trim() {
        "€" => "EUR".parse().ok(),
        "£" => "GBP".parse().ok(),
        word => word.parse().ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(sign: DecimalSign, text: &str) -> Option<(String, Option<String>)> {
        let read = sign.read(text)?;
        let currency = read.currency.map(|currency| currency.to_string());
        Some((read.amount.to_string(), currency))
    }

    #[test]
    fn amounts_are_read_as_price_lists_write_them() {
        for (sign, text, amount, currency) in [
            (DecimalSign::Comma, "12,5", "12.50", None),
            (DecimalSign::Comma, "1.234,50 €", "1234.50", Some("EUR")),
            (DecimalSign::Comma, "12,- EUR", "12.00", Some("EUR")),
            (DecimalSign::Comma, "12,–", "12.00", None),
            (DecimalSign::Comma, "1.234", "1234.00", None),
            (DecimalSign::Point, "1,234,567.8", "1234567.80", None),
            (DecimalSign::Point, "Fr. 1'234.50", "1234.50", None),
            (DecimalSign::Point, "CHF 5", "5.00", Some("CHF")),
            (DecimalSign::Point, "$5.25", "5.25", None),
            (
                DecimalSign::Comma,
                "1\u{a0}234,5\u{a0}€",
                "1234.50",
                Some("EUR"),
            ),
        ] {
            let expected = (amount.to_owned(), currency.map(str::to_owned));
            assert_eq!(read(sign, text), Some(expected), "{text}");
        }
    }

    #[test]
    fn what_could_mean_another_amount_is_refused() {
        for (sign, text) in [
            (DecimalSign::Comma, "12.50"),
            (DecimalSign::Point, "12,50"),
            (DecimalSign::Point, "€.50"),
            (DecimalSign::Comma, "1.23.456"),
            (DecimalSign::Comma, ".500"),
            (DecimalSign::Comma, "-5"),
            (DecimalSign::Comma, "5-"),
            (DecimalSign::Comma, "3 St. 5"),
            (DecimalSign::Comma, "EUR 5 USD"),
            (DecimalSign::Comma, "auf Anfrage"),
            (DecimalSign::Comma, ""),
        ] {
            assert_eq!(read(sign, text), None, "{text}");
        }
    }
}
