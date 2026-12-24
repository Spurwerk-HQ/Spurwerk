// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The prices of the user.

use std::collections::BTreeMap;

use spwk_shared_kernel::api::ArticleKey;

use crate::price::Price;
use crate::price::PriceEntry;

/// The most prices of a list.
const MOST_PRICES: usize = 200_000;

/// The prices that the user keeps, by brand and article number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PriceList(BTreeMap<ArticleKey, PriceEntry>);

/// The list would hold more prices than it can.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a price list holds at most {MOST_PRICES} prices")]
pub struct TooManyPrices;

impl PriceList {
    /// This list with `entries`, which take the place of those for the same articles; of several
    /// for one article, the last counts.
    ///
    /// # Errors
    ///
    /// Returns an error if the list would hold too many prices.
    pub fn with(
        mut self,
        entries: impl IntoIterator<Item = PriceEntry>,
    ) -> Result<Self, TooManyPrices> {
        for entry in entries {
            let key = ArticleKey::new(entry.brand(), entry.number());
            self.0.insert(key, entry);
            if self.0.len() > MOST_PRICES {
                return Err(TooManyPrices);
            }
        }
        Ok(self)
    }

    /// This list without the price of an article.
    #[must_use]
    pub fn without(mut self, article: &ArticleKey) -> Self {
        self.0.remove(article);
        self
    }

    /// The prices by brand and number.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = &PriceEntry> {
        self.0.values()
    }

    /// The price of the article `number` of `brand`.
    #[must_use]
    pub fn price(&self, brand: &str, number: &str) -> Option<Price> {
        let entry = self.0.get(&ArticleKey::new(brand, number));
        entry.map(PriceEntry::price)
    }

    /// The price of the article with this key.
    #[must_use]
    pub fn get(&self, article: &ArticleKey) -> Option<Price> {
        self.0.get(article).map(PriceEntry::price)
    }

    /// The price of an article with several `names`, each a brand and a number; the first of them
    /// that has a price counts.
    #[must_use]
    pub fn price_of<'a>(
        &self,
        names: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Option<Price> {
        let mut names = names.into_iter();
        names.find_map(|(brand, number)| self.price(brand, number))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amount::Amount;

    fn price(amount: &str) -> Price {
        Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: "EUR".parse().unwrap(),
        }
    }

    fn entry(brand: &str, number: &str, amount: &str) -> PriceEntry {
        PriceEntry::new(brand, number, price(amount)).unwrap()
    }

    #[test]
    fn an_article_is_found_under_each_of_its_numbers() {
        let list = PriceList::default();
        let list = list.with([entry("Example", "S1 old", "4")]).unwrap();
        assert_eq!(list.price("EXAMPLE", " s1  OLD "), Some(price("4")));
        assert_eq!(list.price("Other", "S1 old"), None);
        let names = [("Example", "S1"), ("Example", "S1 old")];
        assert_eq!(list.price_of(names), Some(price("4")));
        let list = list.with([entry("Example", "S1", "5")]).unwrap();
        assert_eq!(list.price_of(names), Some(price("5")));
    }

    #[test]
    fn a_later_price_takes_the_place_of_the_earlier_one() {
        let entries = [entry("Example", "S1", "4"), entry("example", "s1", "5")];
        let list = PriceList::default().with(entries).unwrap();
        assert_eq!(list.entries().len(), 1);
        assert_eq!(list.price("Example", "S1"), Some(price("5")));
        let list = list.without(&ArticleKey::new("Example", "S1"));
        assert_eq!(list, PriceList::default());
    }
}
