// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Amounts of money.

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

/// The parts of one unit of a currency that are counted.
const STEPS: u64 = 10_u64.pow(DECIMALS);
/// The decimal places that an amount can have.
const DECIMALS: u32 = 4;
/// The decimal places that are always shown.
const SHOWN_DECIMALS: usize = 2;

/// An exact amount of money without its currency, never negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(u64);

impl Amount {
    /// The largest price of one article.
    pub const LARGEST_PRICE: Self = Self(1_000_000 * STEPS);

    /// Reads digits with at most one point and four digits behind it, such as `12.5`.
    #[must_use]
    pub fn from_decimal(text: &str) -> Option<Self> {
        let (whole, part) = text.split_once('.').unwrap_or((text, "0"));
        let is_number =
            |text: &str| !text.is_empty() && text.bytes().all(|digit| digit.is_ascii_digit());
        let missing = usize::try_from(DECIMALS).ok()?.checked_sub(part.len())?;
        if !is_number(whole) || !is_number(part) {
            return None;
        }
        let whole: u64 = whole.parse().ok()?;
        let part: u64 = format!("{part}{}", "0".repeat(missing)).parse().ok()?;
        whole.checked_mul(STEPS)?.checked_add(part).map(Self)
    }

    /// The amount for `count` things; the largest there is where it does not fit.
    #[must_use]
    pub fn times(self, count: usize) -> Self {
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        Self(self.0.saturating_mul(count))
    }

    /// Both amounts together; the largest there is where they do not fit.
    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

/// Writes the amount with a point and two to four decimal places, as [`Amount::from_decimal`]
/// reads it.
impl Display for Amount {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let part = format!("{:04}", self.0 % STEPS);
        let kept = part.trim_end_matches('0').len().max(SHOWN_DECIMALS);
        let part: String = part.chars().take(kept).collect();
        write!(formatter, "{}.{part}", self.0 / STEPS)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn an_amount_is_written_as_it_is_read() {
        for (read, written) in [
            ("0", "0.00"),
            ("12", "12.00"),
            ("12.5", "12.50"),
            ("0.0125", "0.0125"),
            ("007.990", "7.99"),
        ] {
            let amount = Amount::from_decimal(read).unwrap();
            assert_eq!(amount.to_string(), written);
        }
    }

    #[test]
    fn what_is_no_amount_is_refused() {
        for text in [
            "", ".", "1.", ".5", "-1", "+1", "1,5", "1.00005", "1 0", "1.2.3", "٣",
        ] {
            assert_eq!(Amount::from_decimal(text), None, "{text}");
        }
        assert_eq!(Amount::from_decimal(&"9".repeat(30)), None);
        assert_eq!(Amount::from_decimal(&u64::MAX.to_string()), None);
    }

    #[test]
    fn sums_are_exact() {
        let cent = Amount::from_decimal("0.1").unwrap();
        let sum = (0..3).fold(Amount::default(), |sum, _| sum.plus(cent));
        assert_eq!(sum, cent.times(3));
        assert_eq!(sum.to_string(), "0.30");
        assert_eq!(Amount(u64::MAX).times(2), Amount(u64::MAX));
    }

    proptest! {
        #[test]
        fn every_amount_survives_writing(steps: u64) {
            let amount = Amount(steps);
            prop_assert_eq!(Amount::from_decimal(&amount.to_string()), Some(amount));
        }
    }
}
