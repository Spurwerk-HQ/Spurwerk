// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the columns of a list are called.

use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedRecord;
use spwk_prices::api::PriceEntry;

/// Where the brand of an article stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brand {
    /// In this column.
    Column(usize),
    /// Nowhere, because every article is of this brand.
    Same(String),
}

impl Brand {
    /// Whether the user or the file says where the brand stands.
    pub(crate) fn is_told(&self) -> bool {
        match self {
            Self::Column(_) => true,
            Self::Same(brand) => !brand.trim().is_empty(),
        }
    }

    /// The brand of `record`; empty where it has none.
    pub(crate) fn of<'a>(&'a self, record: &'a ImportedRecord) -> &'a str {
        match self {
            Self::Column(column) => field(record, Some(*column)),
            Self::Same(brand) => brand,
        }
    }

    /// What `record` itself says about the brand; empty where the user says it.
    pub(crate) fn written<'a>(&self, record: &'a ImportedRecord) -> &'a str {
        match self {
            Self::Column(column) => field(record, Some(*column)),
            Self::Same(_) => "",
        }
    }
}

/// What a column holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Column {
    Brand,
    Number,
    Price,
    Quantity,
    Name,
}

impl Column {
    /// The names in English and German, only their letters in lower case; those that say most go
    /// first.
    const fn names(self) -> &'static [&'static str] {
        match self {
            Self::Brand => &[
                "brand",
                "marke",
                "hersteller",
                "manufacturer",
                "maker",
                "vendor",
            ],
            Self::Number => &[
                "articlenumber",
                "artikelnummer",
                "herstellernummer",
                "itemnumber",
                "partnumber",
                "productnumber",
                "bestellnummer",
                "number",
                "nummer",
                "articleno",
                "itemno",
                "partno",
                "artikelnr",
                "artnr",
                "bestellnr",
                "bestnr",
                "article",
                "artikel",
                "sku",
                "nr",
                "no",
            ],
            Self::Price => &[
                "unitprice",
                "einzelpreis",
                "stückpreis",
                "priceeach",
                "verkaufspreis",
                "uvp",
                "rrp",
                "msrp",
                "price",
                "preis",
                "vk",
            ],
            Self::Quantity => &[
                "quantity",
                "menge",
                "anzahl",
                "stückzahl",
                "qty",
                "mengestk",
                "mengestück",
                "stück",
                "stk",
                "pieces",
                "pcs",
            ],
            Self::Name => &[
                "name",
                "bezeichnung",
                "artikelbezeichnung",
                "artikelname",
                "articlename",
                "productname",
                "beschreibung",
                "description",
                "title",
                "titel",
            ],
        }
    }

    /// The place of the column in `list`, as its first record names it. The title of a price may go
    /// on, as in "Price (EUR)".
    pub(crate) fn find(self, list: &ImportedList) -> Option<usize> {
        let titles = list.records.first()?.fields.iter();
        let titles: Vec<_> = titles.map(|title| letters(title)).collect();
        let position = |fits: fn(&str, &str) -> bool| {
            let mut names = self.names().iter();
            names.find_map(|name| titles.iter().position(|title| fits(title, name)))
        };
        let exact = position(|title, name| title == name);
        exact.or_else(|| match self {
            Self::Price => position(|title, name| title.starts_with(name)),
            Self::Brand | Self::Number | Self::Quantity | Self::Name => None,
        })
    }
}

fn letters(title: &str) -> String {
    let letters = title.chars().filter(|sign| sign.is_alphabetic());
    letters.flat_map(char::to_lowercase).collect()
}

/// The field of `record` in `column`; empty where it has none.
pub(crate) fn field(record: &ImportedRecord, column: Option<usize>) -> &str {
    let field = column.and_then(|column| record.fields.get(column));
    field.map_or("", String::as_str)
}

/// Whether `text` is longer than a brand or an article number may be.
pub(crate) fn is_long_name(text: &str) -> bool {
    text.trim().chars().nth(PriceEntry::LONGEST_NAME).is_some()
}

/// What the first record of `list` says in each column that any record has.
#[must_use]
pub fn column_titles(list: &ImportedList) -> Vec<&str> {
    let records = list.records.iter();
    let width = records.map(|record| record.fields.len()).max();
    let first = list.records.first().map_or(&[][..], |first| &first.fields);
    let titles = (0..width.unwrap_or_default()).map(|column| first.get(column));
    titles
        .map(|title| title.map_or("", String::as_str))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_list::list;

    #[test]
    fn every_column_has_a_title() {
        assert_eq!(column_titles(&list(&["a", "b;c"])), ["a", ""]);
    }

    #[test]
    fn columns_are_found_by_their_titles() {
        let columns = |title: &str| {
            let list = list(&[title]);
            [
                Column::Brand,
                Column::Number,
                Column::Price,
                Column::Quantity,
                Column::Name,
            ]
            .map(|column| column.find(&list))
        };
        for (title, expected) in [
            (
                "Hersteller;Artikel-Nr.;Bezeichnung;Preis (EUR);Menge (Stk.)",
                [0, 1, 3, 4, 2],
            ),
            ("name;number;unit price;brand;Qty.", [3, 1, 2, 4, 0]),
            ("Titel;Art.-Nr.;Marke;UVP;Anzahl", [2, 1, 3, 4, 0]),
        ] {
            assert_eq!(columns(title), expected.map(Some), "{title}");
        }
        assert_eq!(columns("Example;G1;3,95;2;Track"), [None; 5]);
    }
}
