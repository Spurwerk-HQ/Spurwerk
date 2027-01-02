// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! All articles together.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::article::Article;
use crate::article_id::ArticleId;

/// The articles that a layout can be planned with.
///
/// Articles are shared, so that a snapshot of the Catalogue for another thread copies none.
#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    articles: BTreeMap<ArticleId, Arc<Article>>,
}

impl Catalogue {
    /// Adds an article, or replaces the one with its ID.
    pub fn insert(&mut self, article: Article) {
        self.articles.insert(article.id, Arc::new(article));
    }

    /// Takes out an article.
    pub fn remove(&mut self, id: ArticleId) -> Option<Arc<Article>> {
        self.articles.remove(&id)
    }

    /// The article with this ID.
    #[must_use]
    pub fn article(&self, id: ArticleId) -> Option<&Arc<Article>> {
        self.articles.get(&id)
    }

    /// Every article in the order of its ID.
    pub fn articles(&self) -> impl Iterator<Item = &Arc<Article>> {
        self.articles.values()
    }

    /// The articles that ever carried `number`, whatever the brand and the case of letters.
    pub fn with_number<'a>(&'a self, number: &'a str) -> impl Iterator<Item = &'a Arc<Article>> {
        self.articles().filter(move |article| {
            article
                .numbers
                .iter()
                .any(|known| known.number.eq_ignore_ascii_case(number))
        })
    }
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::Length;
    use spwk_shared_kernel::api::Scale;

    use super::*;
    use crate::article::ArticleNumber;
    use crate::article::NumberStatus;
    use crate::article::TrackArticle;
    use crate::measures::Measures;
    use crate::origin::Origin;
    use crate::value::Value;

    fn article(numbers: &[(&str, NumberStatus)]) -> Article {
        let measures = Measures::Straight {
            length: Value::plain(Length::from_millimetres(100.0)),
        };
        Article {
            id: ArticleId::from_random([7; 16]),
            numbers: numbers
                .iter()
                .map(|(number, status)| ArticleNumber {
                    brand: "Example".to_owned(),
                    number: (*number).to_owned(),
                    status: *status,
                })
                .collect(),
            names: BTreeMap::from([("en".to_owned(), "Straight".to_owned())]),
            origin: Origin::Own,
            track: TrackArticle {
                scale: Scale::new(87.0).unwrap(),
                gauge: Length::from_millimetres(16.5),
                geometry: measures.geometry().unwrap(),
                measures,
            },
        }
    }

    #[test]
    fn finds_an_article_under_every_number_it_had() {
        let mut catalogue = Catalogue::default();
        catalogue.insert(article(&[
            ("G100", NumberStatus::Former),
            ("G101", NumberStatus::Current),
        ]));
        assert_eq!(catalogue.with_number("g100").count(), 1);
        assert_eq!(catalogue.with_number("G1").count(), 0);
        let found = catalogue.with_number("G101").next().unwrap();
        assert_eq!(found.number().unwrap().number, "G101");
    }

    #[test]
    fn a_name_falls_back_to_english() {
        let article = article(&[]);
        assert_eq!(article.name("de"), Some("Straight"));
        assert_eq!(article.number(), None);
    }
}
