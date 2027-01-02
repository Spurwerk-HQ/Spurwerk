// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What one article costs.

use spwk_shared_kernel::api::is_plain_line;

use crate::amount::Amount;
use crate::currency::Currency;

/// An amount in its currency.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Price {
    /// How much.
    pub amount: Amount,
    /// Of what.
    pub currency: Currency,
}

impl Price {
    /// The price of `count` things.
    #[must_use]
    pub fn times(self, count: usize) -> Self {
        Self {
            amount: self.amount.times(count),
            ..self
        }
    }
}

/// The price of one article, which its brand and number name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceEntry {
    brand: String,
    number: String,
    price: Price,
}

/// Why something is no entry of a price list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PriceEntryError {
    /// The brand is empty, too long or holds characters that disguise it.
    #[error("the brand cannot be used")]
    Brand,
    /// The article number is empty, too long or holds characters that disguise it.
    #[error("the article number cannot be used")]
    Number,
    /// The price is above the largest one.
    #[error("the price is too high")]
    Price,
}

impl PriceEntry {
    /// The most characters of a brand and of an article number.
    pub const LONGEST_NAME: usize = 200;

    /// The price of the article `number` of `brand`, both without the spaces around them.
    ///
    /// # Errors
    ///
    /// The error says what cannot be used.
    pub fn new(brand: &str, number: &str, price: Price) -> Result<Self, PriceEntryError> {
        let name = |text: &str| {
            let text = text.trim();
            let is_name = !text.is_empty() && is_plain_line(text, Self::LONGEST_NAME);
            is_name.then(|| text.to_owned())
        };
        if price.amount > Amount::LARGEST_PRICE {
            return Err(PriceEntryError::Price);
        }
        Ok(Self {
            brand: name(brand).ok_or(PriceEntryError::Brand)?,
            number: name(number).ok_or(PriceEntryError::Number)?,
            price,
        })
    }

    /// The brand as the user or the file writes it.
    #[must_use]
    pub fn brand(&self) -> &str {
        &self.brand
    }

    /// The article number as the user or the file writes it.
    #[must_use]
    pub fn number(&self) -> &str {
        &self.number
    }

    /// The price of one.
    #[must_use]
    pub const fn price(&self) -> Price {
        self.price
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn price(amount: &str) -> Price {
        Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: "EUR".parse().unwrap(),
        }
    }

    #[test]
    fn an_entry_names_its_article() {
        let entry = PriceEntry::new(" Example ", "G1 ", price("3.95")).unwrap();
        assert_eq!((entry.brand(), entry.number()), ("Example", "G1"));
        assert_eq!(entry.price().times(2), price("7.90"));
        for (brand, number, amount, error) in [
            (" ", "G1", "1", PriceEntryError::Brand),
            ("Example", "", "1", PriceEntryError::Number),
            ("Example", "G\n1", "1", PriceEntryError::Number),
            ("Example", "G1", "1000000.01", PriceEntryError::Price),
        ] {
            assert_eq!(PriceEntry::new(brand, number, price(amount)), Err(error));
        }
        let long = "x".repeat(201);
        let entry = PriceEntry::new(&long, "1", price("1"));
        assert_eq!(entry, Err(PriceEntryError::Brand));
    }
}
