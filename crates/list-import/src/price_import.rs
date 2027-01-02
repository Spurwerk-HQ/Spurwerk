// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a list of prices would change.

use std::collections::BTreeSet;

use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedRecord;
use spwk_ports_interchange::api::is_formula;
use spwk_prices::api::Price;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceEntry;
use spwk_prices::api::PriceEntryError;
use spwk_prices::api::PriceList;
use spwk_shared_kernel::api::ArticleKey;

use crate::column;
use crate::column::is_long_name;
use crate::known_articles::KnownArticle;
use crate::known_articles::KnownArticles;
use crate::price_reading::PriceReading;
use crate::price_reading::UnknownArticles;

/// Why a row gives no price.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PriceProblem {
    /// Its fields cannot be told apart.
    Fields,
    /// It names no brand.
    Brand,
    /// It names no article number.
    Number,
    /// Its price is none that can be read.
    Price,
    /// Its price is of another currency than the user states.
    Currency,
    /// One of its texts is a formula, which a spreadsheet program would compute.
    Formula,
    /// One of its texts is too long.
    LongText,
}

/// What becomes of a row, in the order in which the user has to see them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceOutcome {
    /// Its price takes the place of this one.
    Replaces(Price),
    /// It cannot be used.
    Unreadable(PriceProblem),
    /// Nobody knows its article, and its price is left out.
    Unknown,
    /// Nobody knows its article, and its price is kept.
    UnknownKept,
    /// The article had no price.
    New,
    /// The article has this price already.
    Same,
    /// A later row has the price of the same article.
    Repeated,
}

impl PriceOutcome {
    const fn rank(self) -> u8 {
        match self {
            Self::Replaces(_) => 0,
            Self::Unreadable(_) => 1,
            Self::Unknown | Self::UnknownKept => 2,
            Self::New => 3,
            Self::Same => 4,
            Self::Repeated => 5,
        }
    }

    /// Whether the price of the row is taken over.
    #[must_use]
    pub const fn is_taken(self) -> bool {
        match self {
            Self::Replaces(_) | Self::UnknownKept | Self::New => true,
            Self::Unreadable(_) | Self::Unknown | Self::Same | Self::Repeated => false,
        }
    }
}

/// A row of the list with its meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriceRow {
    /// The number of its first line in the file, from 1.
    pub line: usize,
    /// The brand as the list writes it.
    pub brand: String,
    /// The article number as the list writes it.
    pub number: String,
    /// The price, or the text that stands for it.
    pub price: Result<Price, String>,
    /// What becomes of it.
    pub outcome: PriceOutcome,
}

/// What a list of prices would change, before it changes anything (R-IO-17).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PriceImport {
    rows: Vec<PriceRow>,
    command: PriceCommand,
}

impl PriceImport {
    /// Reads `list` as `reading` says and compares it with `prices`.
    ///
    /// A first record without a price is taken for the titles of the columns.
    #[must_use]
    pub fn new(
        list: &ImportedList,
        reading: &PriceReading,
        known: &KnownArticles,
        prices: &PriceList,
    ) -> Self {
        let mut import = Self::default();
        let mut later = BTreeSet::new();
        let first = list.records.first().map(|record| record.line);
        for record in list.records.iter().rev() {
            let entry = entry(record, reading);
            if entry == Err(PriceProblem::Price) && Some(record.line) == first {
                continue;
            }
            let outcome = match &entry {
                Ok(entry) => {
                    let article = known.find(entry.brand(), entry.number());
                    import.take(
                        entry,
                        article.map(AsRef::as_ref),
                        reading,
                        (prices, &mut later),
                    )
                }
                Err(problem) => PriceOutcome::Unreadable(*problem),
            };
            let text = column::field(record, reading.price);
            import.rows.push(PriceRow {
                line: record.line,
                brand: reading.brand.of(record).to_owned(),
                number: column::field(record, reading.number).to_owned(),
                price: entry.map_or_else(|_| Err(text.to_owned()), |entry| Ok(entry.price())),
                outcome,
            });
        }
        let unreadable = list.unreadable.iter().map(|line| PriceRow {
            line: *line,
            brand: String::new(),
            number: String::new(),
            price: Err(String::new()),
            outcome: PriceOutcome::Unreadable(PriceProblem::Fields),
        });
        import.rows.extend(unreadable);
        import
            .rows
            .sort_by_key(|row| (row.outcome.rank(), row.line));
        import
    }

    /// The rows: first those that replace a price, then those that are left out, then the others.
    #[must_use]
    pub fn rows(&self) -> &[PriceRow] {
        &self.rows
    }

    /// Keeps the prices that are taken over, those of known articles only under their present
    /// numbers.
    #[must_use]
    pub const fn command(&self) -> &PriceCommand {
        &self.command
    }

    /// Notes the price of a row; `later` holds the articles of the rows behind it.
    fn take(
        &mut self,
        entry: &PriceEntry,
        article: Option<&KnownArticle>,
        reading: &PriceReading,
        (prices, later): (&PriceList, &mut BTreeSet<ArticleKey>),
    ) -> PriceOutcome {
        let own = ArticleKey::new(entry.brand(), entry.number());
        let keys = article.map_or(std::slice::from_ref(&own), |article| &article.keys);
        if keys.iter().any(|key| later.contains(key)) {
            return PriceOutcome::Repeated;
        }
        later.extend(keys.iter().cloned());
        let before = keys.iter().find_map(|key| prices.get(key));
        if before == Some(entry.price()) {
            return PriceOutcome::Same;
        }
        if article.is_none() && reading.unknown == UnknownArticles::LeftOut && before.is_none() {
            return PriceOutcome::Unknown;
        }
        let present = article.and_then(|article| {
            PriceEntry::new(&article.brand, &article.number, entry.price()).ok()
        });
        let present = present.unwrap_or_else(|| entry.clone());
        self.command.keep.push(present);
        self.command.remove.extend_from_slice(keys);
        match before {
            Some(before) => PriceOutcome::Replaces(before),
            None if article.is_none() => PriceOutcome::UnknownKept,
            None => PriceOutcome::New,
        }
    }
}

fn entry(record: &ImportedRecord, reading: &PriceReading) -> Result<PriceEntry, PriceProblem> {
    let text = column::field(record, reading.price);
    let written = reading.decimal_sign.read(text).ok_or(PriceProblem::Price)?;
    let currency = written.currency.or(reading.currency);
    let currency = currency.filter(|currency| Some(*currency) == reading.currency);
    let price = Price {
        amount: written.amount,
        currency: currency.ok_or(PriceProblem::Currency)?,
    };
    let brand = reading.brand.of(record);
    let number = column::field(record, reading.number);
    if [reading.brand.written(record), number]
        .into_iter()
        .any(is_formula)
    {
        return Err(PriceProblem::Formula);
    }
    if [brand, number].into_iter().any(is_long_name) {
        return Err(PriceProblem::LongText);
    }
    PriceEntry::new(brand, number, price).map_err(|error| match error {
        PriceEntryError::Brand => PriceProblem::Brand,
        PriceEntryError::Number => PriceProblem::Number,
        PriceEntryError::Price | _ => PriceProblem::Price,
    })
}

#[cfg(test)]
mod tests {
    use spwk_prices::api::Amount;
    use spwk_prices::api::PriceEditor;

    use super::*;
    use crate::column::Brand;
    use crate::test_list::known;
    use crate::test_list::list;

    fn price(amount: &str) -> Price {
        Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: "EUR".parse().unwrap(),
        }
    }

    fn entry(number: &str, amount: &str) -> PriceEntry {
        PriceEntry::new("Example", number, price(amount)).unwrap()
    }

    fn import(lines: &[&str], prices: &PriceList, unknown: UnknownArticles) -> PriceImport {
        let list = list(lines);
        let mut reading = PriceReading::recognised(&list);
        reading.currency = "EUR".parse().ok();
        reading.unknown = unknown;
        PriceImport::new(&list, &reading, &known(), prices)
    }

    fn outcomes(import: &PriceImport) -> Vec<(usize, PriceOutcome)> {
        let rows = import.rows().iter();
        rows.map(|row| (row.line, row.outcome)).collect()
    }

    #[test]
    fn a_row_with_a_text_that_is_too_long_is_told() {
        let row = |length: usize| format!("Example;X{};3", "9".repeat(length - 1));
        let lines = ["Marke;Nummer;Preis", &row(200), &row(201)];
        let import = import(&lines, &PriceList::default(), UnknownArticles::Kept);
        let expected = [
            (3, PriceOutcome::Unreadable(PriceProblem::LongText)),
            (2, PriceOutcome::UnknownKept),
        ];
        assert_eq!(outcomes(&import), expected);
    }

    #[test]
    fn what_replaces_a_price_comes_first_and_every_row_is_told() {
        let prices = PriceList::default().with([entry("G200", "2"), entry("J1", "1")]);
        let prices = prices.unwrap();
        let lines = [
            "Marke;Nummer;Preis",
            "Example;X9;7",
            "Example;W3;24,5",
            "Example;W3;25",
            "Example;R360;",
            "Example;;3",
            ";R360;3",
            "Example;R360;3 USD",
            "Example;=1+1;3",
            "Example;J1;1,00",
            "example;g200;2,50",
        ];
        let import = import(&lines, &prices, UnknownArticles::LeftOut);
        let unreadable = PriceOutcome::Unreadable;
        let expected = [
            (11, PriceOutcome::Replaces(price("2"))),
            (5, unreadable(PriceProblem::Price)),
            (6, unreadable(PriceProblem::Number)),
            (7, unreadable(PriceProblem::Brand)),
            (8, unreadable(PriceProblem::Currency)),
            (9, unreadable(PriceProblem::Formula)),
            (2, PriceOutcome::Unknown),
            (4, PriceOutcome::New),
            (10, PriceOutcome::Same),
            (3, PriceOutcome::Repeated),
        ];
        assert_eq!(outcomes(&import), expected);
        let mut editor = PriceEditor::new(prices);
        editor.execute(import.command().clone()).unwrap();
        let kept: Vec<_> = editor.prices().entries().cloned().collect();
        assert_eq!(
            kept,
            [entry("G230", "2.5"), entry("J1", "1"), entry("W3", "25")]
        );
    }

    #[test]
    fn prices_of_unknown_articles_are_kept_when_the_user_wants_it() {
        let lines = ["Example;X9;7", "Example;X8;8"];
        let list = list(&lines);
        let mut reading = PriceReading::recognised(&list);
        (reading.brand, reading.number, reading.price) = (Brand::Column(0), Some(1), Some(2));
        reading.currency = "EUR".parse().ok();
        reading.unknown = UnknownArticles::Kept;
        let prices = PriceList::default().with([entry("X8", "9")]).unwrap();
        let import = PriceImport::new(&list, &reading, &known(), &prices);
        let expected = [
            (2, PriceOutcome::Replaces(price("9"))),
            (1, PriceOutcome::UnknownKept),
        ];
        assert_eq!(outcomes(&import), expected);
    }
}
