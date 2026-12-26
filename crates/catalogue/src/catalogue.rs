// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! All articles together.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::article::Article;
use crate::data_set::ImportedSet;
use crate::ids::ArticleId;
use crate::ids::TrackSystemId;
use crate::origin::ThirdPartySource;
use crate::published_set::PublishedSet;
use crate::track_system::TrackSystem;

/// The articles that a layout can be planned with.
///
/// It is a snapshot that shares its articles, so another thread can have it at no cost.
#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    /// Our own data.
    published: Vec<Arc<PublishedSet>>,
    /// Every version that was imported, the latest last.
    imports: Vec<Arc<ImportedSet>>,
    offered: BTreeMap<ArticleId, Arc<Article>>,
}

impl Catalogue {
    /// The Catalogue of everything that was imported, the latest last. Of each collection it offers
    /// the latest version; Projects still find the earlier ones.
    #[must_use]
    pub fn of(imports: Vec<Arc<ImportedSet>>) -> Self {
        let mut offered = BTreeMap::new();
        for (index, import) in imports.iter().enumerate() {
            let mut later = imports.iter().skip(index + 1);
            if later.any(|later| later.source().is_version_of(import.source())) {
                continue;
            }
            for article in import.articles() {
                offered.insert(article.id, Arc::clone(article));
            }
        }
        let published = Vec::new();
        Self {
            published,
            imports,
            offered,
        }
    }

    /// The same Catalogue with our own data.
    #[must_use]
    pub fn with_published(mut self, published: Vec<Arc<PublishedSet>>) -> Self {
        let articles = published.iter().flat_map(|set| set.articles());
        self.offered
            .extend(articles.map(|article| (article.id, Arc::clone(article))));
        self.published = published;
        self
    }

    /// Our own data.
    #[must_use]
    pub fn published(&self) -> &[Arc<PublishedSet>] {
        &self.published
    }

    /// The track system with this ID.
    #[must_use]
    pub fn system(&self, id: TrackSystemId) -> Option<&Arc<TrackSystem>> {
        let mut systems = self.published.iter().flat_map(|set| set.systems());
        systems.find(|system| system.id == id)
    }

    /// Everything that was imported, the latest last.
    #[must_use]
    pub fn imports(&self) -> &[Arc<ImportedSet>] {
        &self.imports
    }

    /// The article with this ID in its latest version.
    #[must_use]
    pub fn article(&self, id: ArticleId) -> Option<&Arc<Article>> {
        self.offered.get(&id)
    }

    /// The article with this ID as `source` holds it.
    #[must_use]
    pub fn article_of(&self, id: ArticleId, source: &ThirdPartySource) -> Option<&Arc<Article>> {
        let mut imports = self.imports.iter();
        let import = imports.find(|import| import.source() == source)?;
        import.article(id)
    }

    /// Every article in its latest version, in the order of the IDs.
    pub fn articles(&self) -> impl Iterator<Item = &Arc<Article>> {
        self.offered.values()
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

    fn source(version: &str) -> ThirdPartySource {
        ThirdPartySource {
            tool: "Example tool".to_owned(),
            collection: "Example H0".to_owned(),
            licence: None,
            version: version.to_owned(),
        }
    }

    fn import(version: &str, article: Article) -> Arc<ImportedSet> {
        Arc::new(ImportedSet::new(source(version), [article]))
    }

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
            origin: Origin::ThirdParty(source("1")),
            replaced_by: None,
            sources: Vec::new(),
            track: TrackArticle::derived(
                Scale::new(87.0).unwrap(),
                Length::from_millimetres(16.5),
                measures,
            )
            .unwrap(),
        }
    }

    #[test]
    fn finds_an_article_under_every_number_it_had() {
        let numbers = [
            ("G100", NumberStatus::Former),
            ("G101", NumberStatus::Current),
        ];
        let catalogue = Catalogue::of(vec![import("1", article(&numbers))]);
        assert_eq!(catalogue.with_number("g100").count(), 1);
        assert_eq!(catalogue.with_number("G1").count(), 0);
        let found = catalogue.with_number("G101").next().unwrap();
        assert_eq!(found.number().unwrap().number, "G101");
    }

    #[test]
    fn offers_the_latest_version_and_keeps_the_earlier_ones() {
        let [old, new] = ["G1", "G2"].map(|number| article(&[(number, NumberStatus::Current)]));
        let id = new.id;
        let catalogue = Catalogue::of(vec![import("1", old.clone()), import("2", new.clone())]);
        assert_eq!(catalogue.articles().count(), 1);
        assert_eq!(**catalogue.article(id).unwrap(), new);
        assert_eq!(**catalogue.article_of(id, &source("1")).unwrap(), old);
        assert_eq!(catalogue.article_of(id, &source("3")), None);
    }

    #[test]
    fn an_article_that_a_later_version_drops_is_not_offered() {
        let old = article(&[]);
        let dropped = Arc::new(ImportedSet::new(source("2"), []));
        let catalogue = Catalogue::of(vec![import("1", old), dropped]);
        assert_eq!(catalogue.articles().count(), 0);
    }

    #[test]
    fn a_name_falls_back_to_english() {
        let article = article(&[]);
        assert_eq!(article.name("de"), Some("Straight"));
        assert_eq!(article.number(), None);
    }
}
