// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a layout needs beside what a list from a file holds (R-IO-7).

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_shared_kernel::api::ArticleKey;

use crate::listed_parts::ListedPart;
use crate::listed_parts::ListedParts;
use crate::parts::Part;
use crate::parts::PartKind;

/// How what the file holds differs from what the layout needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Balance {
    /// So many more are needed.
    Missing(usize),
    /// There are as many as are needed.
    Exact,
    /// So many are left over.
    Spare(usize),
    /// One of the quantities is not known.
    Unknown,
}

/// One article that the layout needs, the file holds, or both.
#[derive(Clone, Debug, PartialEq)]
pub struct ComparedPart {
    /// What the layout needs, if it needs the article.
    pub kind: Option<PartKind>,
    /// What the file says, if it names the article.
    pub listed: Option<ListedPart>,
    /// How many the layout needs, or `None` if that cannot be told.
    pub needed: Option<usize>,
    /// How many the file holds, or `None` if it does not say.
    pub held: Option<usize>,
}

impl ComparedPart {
    /// The brand and number, those of the layout first.
    #[must_use]
    pub fn article(&self) -> (&str, &str) {
        let kind = self.kind.as_ref();
        let needed = kind.and_then(|kind| kind.names().first().copied());
        let listed = self.listed.as_ref();
        let listed = listed.map(|part| (part.brand.as_str(), part.number.as_str()));
        needed.or(listed).unwrap_or_default()
    }

    /// The difference between both quantities.
    #[must_use]
    pub fn balance(&self) -> Balance {
        let Some((needed, held)) = self.needed.zip(self.held) else {
            return Balance::Unknown;
        };
        match held.cmp(&needed) {
            Ordering::Less => Balance::Missing(needed - held),
            Ordering::Equal => Balance::Exact,
            Ordering::Greater => Balance::Spare(held - needed),
        }
    }
}

/// Every article of a layout and of a file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartComparison {
    /// The articles that the layout needs, in its order, and then the others of the file.
    pub parts: Vec<ComparedPart>,
    /// How many parts of the layout have no article number to compare.
    pub without_number: usize,
}

impl PartComparison {
    /// Compares the parts `needed` by a layout with those `listed` in a file, under each of their
    /// numbers.
    #[must_use]
    pub fn new(needed: &[Part], listed: &ListedParts) -> Self {
        let mut places = BTreeMap::new();
        for (place, part) in listed.parts.iter().enumerate() {
            for key in &part.keys {
                places.entry(key).or_insert(place);
            }
        }
        let mut comparison = Self::default();
        // The row of each part of the file that a part of the layout has met.
        let mut rows: BTreeMap<usize, usize> = BTreeMap::new();
        for part in needed {
            let names = part.kind.names();
            if names.is_empty() {
                comparison.without_number += 1;
                continue;
            }
            let keys = names
                .iter()
                .map(|(brand, number)| ArticleKey::new(brand, number));
            let met: BTreeSet<_> = keys.filter_map(|key| places.get(&key).copied()).collect();
            let row = met.iter().find_map(|place| rows.get(place)).copied();
            let row = row.unwrap_or(comparison.parts.len());
            if row == comparison.parts.len() {
                comparison.parts.push(ComparedPart {
                    kind: Some(part.kind.clone()),
                    listed: None,
                    needed: Some(0),
                    held: Some(0),
                });
            }
            let Some(compared) = comparison.parts.get_mut(row) else {
                continue;
            };
            compared.needed = sum(compared.needed, part.quantity);
            for place in met {
                if rows.contains_key(&place) {
                    continue;
                }
                rows.insert(place, row);
                if let Some(part) = listed.parts.get(place) {
                    compared.held = sum(compared.held, part.quantity);
                    compared.listed.get_or_insert_with(|| part.clone());
                }
            }
        }
        let others = listed.parts.iter().enumerate();
        let others = others.filter(|(place, _)| !rows.contains_key(place));
        comparison
            .parts
            .extend(others.map(|(_, part)| ComparedPart {
                kind: None,
                listed: Some(part.clone()),
                needed: Some(0),
                held: part.quantity,
            }));
        comparison
    }
}

/// Both quantities together, or `None` if one is not known.
fn sum(one: Option<usize>, other: Option<usize>) -> Option<usize> {
    one.zip(other).map(|(one, other)| one.saturating_add(other))
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::ArticleId;
    use spwk_catalogue::api::ArticleNumber;
    use spwk_catalogue::api::NumberStatus;
    use spwk_catalogue::api::ThirdPartySource;

    use super::*;
    use crate::article_use::ArticleReference;
    use crate::article_use::ArticleUse;

    fn needed(key: u8, number: &str, quantity: Option<usize>) -> Part {
        let reference = ArticleReference {
            id: ArticleId::from_random([key; 16]),
            number: Some(ArticleNumber {
                brand: "Example".to_owned(),
                number: number.to_owned(),
                status: NumberStatus::Current,
            }),
            source: ThirdPartySource {
                tool: "Tool".to_owned(),
                collection: "H0".to_owned(),
                licence: None,
                version: "1".to_owned(),
            },
        };
        Part {
            kind: PartKind::Article(ArticleUse::Referenced(reference)),
            quantity,
            length: None,
        }
    }

    fn listed(numbers: &[&str], quantity: Option<usize>) -> ListedPart {
        let keys = numbers.iter().map(|one| ArticleKey::new("example", one));
        ListedPart {
            brand: "EXAMPLE".to_owned(),
            number: (*numbers.first().unwrap()).to_owned(),
            name: String::new(),
            quantity,
            keys: keys.collect(),
            article: None,
        }
    }

    fn compare(needed: &[Part], parts: Vec<ListedPart>) -> PartComparison {
        let file = "own.csv".to_owned();
        PartComparison::new(needed, &ListedParts { file, parts })
    }

    fn rows(comparison: &PartComparison) -> Vec<(&str, Option<usize>, Option<usize>, Balance)> {
        let rows = comparison.parts.iter();
        rows.map(|row| (row.article().1, row.needed, row.held, row.balance()))
            .collect()
    }

    #[test]
    fn every_article_of_either_side_has_one_row() {
        let free = Part {
            kind: PartKind::FreeTrack,
            quantity: None,
            length: None,
        };
        let plan = [
            needed(1, "G1", Some(5)),
            needed(2, "G2", Some(2)),
            needed(3, "G3", Some(1)),
            needed(4, "F9", None),
            free,
        ];
        let file = vec![
            listed(&["X7"], Some(4)),
            listed(&["old G2", "g2"], Some(3)),
            listed(&["G1"], Some(2)),
            listed(&["F9"], Some(1)),
        ];
        let comparison = compare(&plan, file);
        let expected = [
            ("G1", Some(5), Some(2), Balance::Missing(3)),
            ("G2", Some(2), Some(3), Balance::Spare(1)),
            ("G3", Some(1), Some(0), Balance::Missing(1)),
            ("F9", None, Some(1), Balance::Unknown),
            ("X7", Some(0), Some(4), Balance::Spare(4)),
        ];
        assert_eq!(rows(&comparison), expected);
        assert_eq!(comparison.without_number, 1);
    }

    #[test]
    fn versions_of_one_article_share_what_the_file_holds() {
        let plan = [needed(1, "G1", Some(2)), needed(2, "G1", Some(1))];
        let comparison = compare(&plan, vec![listed(&["G1"], Some(3))]);
        let expected = [("G1", Some(3), Some(3), Balance::Exact)];
        assert_eq!(rows(&comparison), expected);
    }
}
