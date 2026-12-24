// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a list is read as prices.

use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedRecord;
use spwk_ports_interchange::api::Separator;
use spwk_prices::api::Currency;
use spwk_prices::api::DecimalSign;

use crate::column;
use crate::column::Brand;
use crate::column::Column;

/// What happens to prices of articles that nobody knows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnknownArticles {
    /// They are left out.
    #[default]
    LeftOut,
    /// They are kept for the day when the article is known.
    Kept,
}

/// What the parts of a list mean, which the user can correct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceReading {
    /// Where the brand stands.
    pub brand: Brand,
    /// The column with the article numbers.
    pub number: Option<usize>,
    /// The column with the price of one.
    pub price: Option<usize>,
    /// How the prices are written.
    pub decimal_sign: DecimalSign,
    /// The currency of prices beside which none stands.
    pub currency: Option<Currency>,
    /// What happens to prices of articles that nobody knows.
    pub unknown: UnknownArticles,
}

impl PriceReading {
    /// What the titles and prices of `list` suggest.
    #[must_use]
    pub fn recognised(list: &ImportedList) -> Self {
        let brand = Column::Brand.find(list);
        let mut reading = Self {
            brand: brand.map_or_else(|| Brand::Same(String::new()), Brand::Column),
            number: Column::Number.find(list),
            price: Column::Price.find(list),
            decimal_sign: usual_sign(list.separator),
            currency: None,
            unknown: UnknownArticles::default(),
        };
        reading.recognise_prices(list);
        reading
    }

    /// Recognises again how the column with the prices is written.
    pub fn recognise_prices(&mut self, list: &ImportedList) {
        let count = |sign: DecimalSign| {
            let records = list.records.iter();
            let texts = records.map(|record| column::field(record, self.price));
            texts.filter(|text| sign.read(text).is_some()).count()
        };
        let usual = usual_sign(list.separator);
        let other = match usual {
            DecimalSign::Point => DecimalSign::Comma,
            DecimalSign::Comma => DecimalSign::Point,
        };
        self.decimal_sign = if count(other) > count(usual) {
            other
        } else {
            usual
        };
        let currency = |record: &ImportedRecord| {
            let price = column::field(record, self.price);
            let in_title = || price.split(|sign: char| !sign.is_alphanumeric() && sign != '€');
            let title = || in_title().find_map(named_currency);
            match self.decimal_sign.read(price) {
                Some(written) => written.currency,
                None => title(),
            }
        };
        self.currency = list.records.iter().find_map(currency);
    }

    /// Whether everything is told that the prices need.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        let has_brand = match &self.brand {
            Brand::Column(_) => true,
            Brand::Same(brand) => !brand.trim().is_empty(),
        };
        has_brand && self.number.is_some() && self.price.is_some() && self.currency.is_some()
    }
}

/// How lists with `separator` write prices most of the time.
const fn usual_sign(separator: Separator) -> DecimalSign {
    match separator {
        Separator::Semicolon => DecimalSign::Comma,
        Separator::Comma | Separator::Tab => DecimalSign::Point,
    }
}

/// The currency that a word of a title names, which only capitals tell from other words.
fn named_currency(word: &str) -> Option<Currency> {
    if word == "€" {
        return "EUR".parse().ok();
    }
    let is_code = word.chars().all(|letter| letter.is_ascii_uppercase());
    let is_kind_of_price = ["UVP", "RRP"].contains(&word);
    (is_code && !is_kind_of_price).then(|| word.parse().ok())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_list::list;

    #[test]
    fn decimal_sign_and_currency_are_recognised() {
        for (lines, sign, currency) in [
            (
                ["Marke;Nummer;Preis", "Example;G1;3,95 €"],
                DecimalSign::Comma,
                Some("EUR"),
            ),
            (
                ["Brand;Number;Price", "Example;G1;3.95"],
                DecimalSign::Point,
                None,
            ),
            (
                ["Marke;Nummer;UVP (CHF)", "Example;G1;1.200"],
                DecimalSign::Comma,
                Some("CHF"),
            ),
        ] {
            let reading = PriceReading::recognised(&list(&lines));
            assert_eq!(reading.decimal_sign, sign, "{lines:?}");
            let expected = currency.map(|code| code.parse().unwrap());
            assert_eq!(reading.currency, expected, "{lines:?}");
            assert_eq!(reading.is_complete(), currency.is_some());
        }
    }

    #[test]
    fn a_list_without_titles_leaves_the_columns_to_the_user() {
        let reading = PriceReading::recognised(&list(&["Example;G1;3,95"]));
        assert_eq!(reading.brand, Brand::Same(String::new()));
        assert_eq!((reading.number, reading.price), (None, None));
    }
}
