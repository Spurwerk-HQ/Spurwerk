// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What tells the articles of a price list apart.

/// The brand and number of an article in a form that can be compared.
///
/// Neither the case of letters nor the spaces between words tell two articles apart.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArticleKey {
    brand: String,
    number: String,
}

impl ArticleKey {
    /// The key of the article `number` of `brand`.
    #[must_use]
    pub fn new(brand: &str, number: &str) -> Self {
        Self {
            brand: comparable(brand),
            number: comparable(number),
        }
    }
}

fn comparable(text: &str) -> String {
    let words: Vec<_> = text.split_whitespace().collect();
    words.join(" ").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_and_spaces_do_not_matter() {
        let key = ArticleKey::new("Example", "S1 old");
        assert_eq!(ArticleKey::new(" EXAMPLE", "s1  Old "), key);
        assert_ne!(ArticleKey::new("Example", "S1old"), key);
        assert_ne!(ArticleKey::new("Example S1", "old"), key);
    }
}
