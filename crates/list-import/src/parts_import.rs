// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a list of parts holds.

use std::collections::BTreeMap;

use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedRecord;
use spwk_ports_interchange::api::is_formula;
use spwk_project::api::ListedPart;
use spwk_shared_kernel::api::ArticleKey;
use spwk_shared_kernel::api::is_storable_text;

use crate::column;
use crate::column::is_long_name;
use crate::known_articles::KnownArticles;
use crate::parts_reading::PartsReading;
use crate::parts_reading::read_quantity;

/// Why a row names no part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PartProblem {
    /// Its fields cannot be told apart.
    Fields,
    /// It names no brand.
    Brand,
    /// It names no article number.
    Number,
    /// Its quantity is no whole number of pieces.
    Quantity,
    /// One of its texts is a formula, which a spreadsheet program would compute.
    Formula,
    /// One of its texts is too long.
    LongText,
}

/// What becomes of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartOutcome {
    /// It cannot be used.
    Unreadable(PartProblem),
    /// Nobody knows its article; the text of the file stands for it.
    Unknown,
    /// Its article is known.
    Known,
    /// Its quantity is added to that of the row in this line, which names the same article.
    Added(usize),
}

impl PartOutcome {
    const fn rank(self) -> u8 {
        match self {
            Self::Unreadable(_) => 0,
            Self::Unknown => 1,
            Self::Known => 2,
            Self::Added(_) => 3,
        }
    }
}

/// A row of the list with its meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartRow {
    /// The number of its first line in the file, from 1.
    pub line: usize,
    /// The brand as the list writes it.
    pub brand: String,
    /// The article number as the list writes it.
    pub number: String,
    /// The quantity as the list writes it.
    pub quantity: String,
    /// What becomes of it.
    pub outcome: PartOutcome,
}

/// What a list of parts holds, before it is opened (R-IO-7, R-IO-17).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartsImport {
    rows: Vec<PartRow>,
    parts: Vec<ListedPart>,
}

impl PartsImport {
    /// Reads `list` as `reading` says; rows with the same article become one part.
    ///
    /// A first record with words in place of the quantity is taken for the titles of the columns.
    #[must_use]
    pub fn new(list: &ImportedList, reading: &PartsReading, known: &KnownArticles) -> Self {
        let mut import = Self::default();
        // The line and the place among the parts of each article.
        let mut seen = BTreeMap::new();
        for (index, record) in list.records.iter().enumerate() {
            let part = part(record, reading, known);
            if index == 0 && part == Err(PartProblem::Quantity) {
                continue;
            }
            let outcome = match part {
                Ok((part, outcome)) => import.take(part, outcome, record.line, &mut seen),
                Err(problem) => PartOutcome::Unreadable(problem),
            };
            import.rows.push(PartRow {
                line: record.line,
                brand: reading.brand.of(record).to_owned(),
                number: column::field(record, reading.number).to_owned(),
                quantity: column::field(record, reading.quantity).to_owned(),
                outcome,
            });
        }
        import
            .rows
            .extend(list.unreadable.iter().map(|line| PartRow {
                line: *line,
                brand: String::new(),
                number: String::new(),
                quantity: String::new(),
                outcome: PartOutcome::Unreadable(PartProblem::Fields),
            }));
        let order = |row: &PartRow| (row.outcome.rank(), row.line);
        import.rows.sort_by_key(order);
        import
    }

    /// The rows: first those that cannot be read, then those with unknown articles.
    #[must_use]
    pub fn rows(&self) -> &[PartRow] {
        &self.rows
    }

    /// The parts in the order of the file, each article once.
    #[must_use]
    pub fn parts(&self) -> &[ListedPart] {
        &self.parts
    }

    fn take(
        &mut self,
        part: ListedPart,
        outcome: PartOutcome,
        line: usize,
        seen: &mut BTreeMap<ArticleKey, (usize, usize)>,
    ) -> PartOutcome {
        let before = part.keys.iter().find_map(|key| seen.get(key)).copied();
        let before = before.and_then(|(line, place)| Some((line, self.parts.get_mut(place)?)));
        if let Some((line, before)) = before {
            let quantities = before.quantity.zip(part.quantity);
            before.quantity = quantities.map(|(one, other)| one.saturating_add(other));
            return PartOutcome::Added(line);
        }
        let place = (line, self.parts.len());
        seen.extend(part.keys.iter().map(|key| (key.clone(), place)));
        self.parts.push(part);
        outcome
    }
}

/// The part that `record` names, and whether its article is known.
///
/// A record without a quantity is one whose quantity nobody knows.
fn part(
    record: &ImportedRecord,
    reading: &PartsReading,
    known: &KnownArticles,
) -> Result<(ListedPart, PartOutcome), PartProblem> {
    let written = |column| column::field(record, column).trim();
    let quantity = match written(reading.quantity) {
        "" => None,
        text => Some(read_quantity(text).ok_or(PartProblem::Quantity)?),
    };
    let brand = reading.brand.of(record).trim();
    if brand.is_empty() {
        return Err(PartProblem::Brand);
    }
    let number = written(reading.number);
    if number.is_empty() {
        return Err(PartProblem::Number);
    }
    let name = written(reading.name);
    if [reading.brand.written(record), number, name]
        .into_iter()
        .any(is_formula)
    {
        return Err(PartProblem::Formula);
    }
    if [brand, number].into_iter().any(is_long_name) || !is_storable_text(name) {
        return Err(PartProblem::LongText);
    }
    let article = known.find(brand, number);
    let part = ListedPart {
        brand: brand.to_owned(),
        number: number.to_owned(),
        name: name.to_owned(),
        quantity,
        keys: article.map_or_else(
            || vec![ArticleKey::new(brand, number)],
            |article| article.keys.clone(),
        ),
        article: article.and_then(|known| known.article.clone()),
    };
    let outcome = if article.is_some() {
        PartOutcome::Known
    } else {
        PartOutcome::Unknown
    };
    Ok((part, outcome))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_list::known;
    use crate::test_list::list;

    fn import(lines: &[&str]) -> PartsImport {
        let list = list(lines);
        PartsImport::new(&list, &PartsReading::recognised(&list), &known())
    }

    #[test]
    fn every_row_is_told_and_unknown_articles_stay() {
        let mut list = list(&[
            "Marke;Nummer;Menge;Bezeichnung",
            "Example;G230;2;Gerade",
            "Other;X9;4 Stk.;Bahnhof",
            "Example;W3;;",
            "Example;;1;",
            ";G230;1;",
            "Example;J1;1,5;",
            "example;g200;3;",
            "Other;x9;1;",
        ]);
        list.unreadable.push(10);
        let import = PartsImport::new(&list, &PartsReading::recognised(&list), &known());
        let rows = import.rows().iter();
        let outcomes: Vec<_> = rows.map(|row| (row.line, row.outcome)).collect();
        let unreadable = PartOutcome::Unreadable;
        let expected = [
            (5, unreadable(PartProblem::Number)),
            (6, unreadable(PartProblem::Brand)),
            (7, unreadable(PartProblem::Quantity)),
            (10, unreadable(PartProblem::Fields)),
            (3, PartOutcome::Unknown),
            (2, PartOutcome::Known),
            (4, PartOutcome::Known),
            (8, PartOutcome::Added(2)),
            (9, PartOutcome::Added(3)),
        ];
        assert_eq!(outcomes, expected);
        let parts = import.parts().iter();
        let parts: Vec<_> = parts
            .map(|part| (&*part.brand, &*part.number, &*part.name, part.quantity))
            .collect();
        let expected = [
            ("Example", "G230", "Gerade", Some(5)),
            ("Other", "X9", "Bahnhof", Some(5)),
            ("Example", "W3", "", None),
        ];
        assert_eq!(parts, expected);
    }

    #[test]
    fn a_row_with_a_formula_is_left_out() {
        let import = import(&[
            "Marke;Nummer;Menge;Bezeichnung",
            "=1+1;G230;1;Gerade",
            "Example;+1+1;1;Gerade",
            "Example;W3;1;@SUM(1)",
            "Example;-24;1;Gerade",
        ]);
        let rows = import.rows().iter();
        let outcomes: Vec<_> = rows.map(|row| (row.line, row.outcome)).collect();
        let formula = PartOutcome::Unreadable(PartProblem::Formula);
        let expected = [
            (2, formula),
            (3, formula),
            (4, formula),
            (5, PartOutcome::Unknown),
        ];
        assert_eq!(outcomes, expected);
        assert_eq!(import.parts().len(), 1);
    }

    #[test]
    fn a_row_with_a_text_that_is_too_long_is_left_out() {
        let row = |number: usize, name: usize| {
            format!("Example;X{};1;{}", "9".repeat(number - 1), "a".repeat(name))
        };
        let rows = [row(200, 10_000), row(201, 1), row(1, 10_001)];
        let [longest, long_number, long_name] = &rows;
        let import = import(&[
            "Marke;Nummer;Menge;Bezeichnung",
            longest,
            long_number,
            long_name,
        ]);
        let rows = import.rows().iter();
        let outcomes: Vec<_> = rows.map(|row| (row.line, row.outcome)).collect();
        let long = PartOutcome::Unreadable(PartProblem::LongText);
        assert_eq!(outcomes, [(3, long), (4, long), (2, PartOutcome::Unknown)]);
    }

    #[test]
    fn the_brand_that_the_user_enters_stays_as_it_is() {
        let list = list(&["Nummer;Menge", "G230;1"]);
        let mut reading = PartsReading::recognised(&list);
        reading.brand = column::Brand::Same("@Example".to_owned());
        let import = PartsImport::new(&list, &reading, &known());
        assert_eq!(import.parts().len(), 1);
    }

    #[test]
    fn a_first_row_with_a_quantity_is_no_title() {
        let list = list(&["Example;G230;2", "Example;W3;1"]);
        let reading = PartsReading {
            brand: column::Brand::Column(0),
            number: Some(1),
            quantity: Some(2),
            name: None,
        };
        let import = PartsImport::new(&list, &reading, &known());
        assert_eq!(import.parts().len(), 2);
    }

    #[test]
    fn a_list_without_known_columns_has_no_parts() {
        assert_eq!(import(&["Example;G230;2"]).parts(), []);
    }
}
