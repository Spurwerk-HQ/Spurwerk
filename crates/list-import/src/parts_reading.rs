// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a list is read as parts.

use spwk_ports_interchange::api::ImportedList;

use crate::column::Brand;
use crate::column::Column;

/// The largest quantity of one row.
const MOST: usize = 1_000_000;

/// What the columns of a list mean, which the user can correct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartsReading {
    /// Where the brand stands.
    pub brand: Brand,
    /// The column with the article numbers.
    pub number: Option<usize>,
    /// The column with the quantities.
    pub quantity: Option<usize>,
    /// The column with what the parts are called, which a list need not have.
    pub name: Option<usize>,
}

impl PartsReading {
    /// What the titles of `list` suggest.
    #[must_use]
    pub fn recognised(list: &ImportedList) -> Self {
        let brand = Column::Brand.find(list);
        Self {
            brand: brand.map_or_else(|| Brand::Same(String::new()), Brand::Column),
            number: Column::Number.find(list),
            quantity: Column::Quantity.find(list),
            name: Column::Name.find(list),
        }
    }

    /// Whether everything is told that the parts need.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.brand.is_told() && self.number.is_some() && self.quantity.is_some()
    }
}

/// The whole number that `text` begins with, or `None` if it is no quantity of pieces.
///
/// A unit such as "Stk." may follow, and decimals that are zero. Three zeros may as well mean
/// thousands, so they are refused.
pub(crate) fn read_quantity(text: &str) -> Option<usize> {
    let is_unit = |sign: char| sign.is_alphabetic() || matches!(sign, '.' | '×' | ' ' | '\u{a0}');
    let number = text.trim().trim_end_matches(is_unit);
    let (whole, decimals) = number.split_once([',', '.']).unwrap_or((number, "0"));
    let is_whole = matches!(decimals, "0" | "00");
    let quantity = is_whole.then(|| whole.parse().ok())??;
    let has_sign = whole.starts_with('+');
    (quantity <= MOST && !has_sign).then_some(quantity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_list::list;

    #[test]
    fn quantities_are_whole_numbers() {
        for (text, expected) in [
            ("12", Some(12)),
            (" 3 Stk.", Some(3)),
            ("4x", Some(4)),
            ("2,00", Some(2)),
            ("2.0", Some(2)),
            ("0", Some(0)),
            ("1000000", Some(MOST)),
            ("1000001", None),
            ("1.000", None),
            ("2,5", None),
            ("-1", None),
            ("+1", None),
            ("Stk.", None),
            ("", None),
            ("99999999999999999999999", None),
        ] {
            assert_eq!(read_quantity(text), expected, "{text}");
        }
    }

    #[test]
    fn a_list_needs_brand_number_and_quantity() {
        let mut reading = PartsReading::recognised(&list(&["Nummer;Menge"]));
        assert_eq!((reading.number, reading.quantity), (Some(0), Some(1)));
        assert!(!reading.is_complete());
        reading.brand = Brand::Same("Example".to_owned());
        assert!(reading.is_complete());
        reading.quantity = None;
        assert!(!reading.is_complete());
    }
}
