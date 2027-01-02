// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a list of articles costs.

use std::collections::BTreeMap;

use crate::amount::Amount;
use crate::currency::Currency;
use crate::price::Price;

/// The costs of several articles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Costs {
    sums: BTreeMap<Currency, Amount>,
    /// How many lines the sums leave out, because their price or quantity is not known.
    pub unknown: usize,
}

impl Costs {
    /// Adds up lines of the quantity and the price of one, where they are known.
    #[must_use]
    pub fn of(lines: impl IntoIterator<Item = (Option<usize>, Option<Price>)>) -> Self {
        let mut costs = Self::default();
        for (quantity, price) in lines {
            let Some(cost) = quantity.zip(price).map(|(count, price)| price.times(count)) else {
                costs.unknown += 1;
                continue;
            };
            let sum = costs.sums.entry(cost.currency).or_default();
            *sum = sum.plus(cost.amount);
        }
        costs
    }

    /// The sum in each currency, by its code.
    pub fn sums(&self) -> impl ExactSizeIterator<Item = Price> {
        let sums = self.sums.iter();
        sums.map(|(currency, amount)| Price {
            amount: *amount,
            currency: *currency,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currencies_are_never_mixed_and_gaps_are_counted() {
        let price = |amount: &str, currency: &str| Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: currency.parse().unwrap(),
        };
        let costs = Costs::of([
            (Some(3), Some(price("1.1", "EUR"))),
            (Some(1), Some(price("2", "CHF"))),
            (Some(2), Some(price("0.35", "EUR"))),
            (None, Some(price("9", "EUR"))),
            (Some(4), None),
        ]);
        let sums: Vec<_> = costs.sums().collect();
        assert_eq!(sums, [price("2", "CHF"), price("4", "EUR")]);
        assert_eq!(costs.unknown, 2);
    }
}
