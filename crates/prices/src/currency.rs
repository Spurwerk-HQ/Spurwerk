// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Currencies.

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// The letters of a code.
const LETTERS: usize = 3;

/// A currency by the form of its code in ISO 4217, such as `EUR`; whether the code is assigned is
/// not checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Currency([char; LETTERS]);

/// The text has not the form of a code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a currency has a code of three letters")]
pub struct NoCurrency;

impl FromStr for Currency {
    type Err = NoCurrency;

    /// Reads three letters from A to Z in either case.
    fn from_str(text: &str) -> Result<Self, NoCurrency> {
        let mut letters = text.trim().chars();
        let mut next = || {
            let letter = letters.next().filter(char::is_ascii_alphabetic);
            letter.map(|letter| letter.to_ascii_uppercase())
        };
        let code = [next(), next(), next()];
        let [Some(first), Some(second), Some(third)] = code else {
            return Err(NoCurrency);
        };
        letters
            .next()
            .is_none()
            .then_some(Self([first, second, third]))
            .ok_or(NoCurrency)
    }
}

impl Display for Currency {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|letter| write!(formatter, "{letter}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_currency_is_a_code_of_three_letters() {
        let read = |text: &str| {
            text.parse::<Currency>()
                .map(|currency| currency.to_string())
        };
        assert_eq!(read(" eur "), Ok("EUR".to_owned()));
        for text in ["", "EU", "EURO", "€", "E1R", "ÄÖÜ"] {
            assert_eq!(read(text), Err(NoCurrency), "{text}");
        }
    }
}
