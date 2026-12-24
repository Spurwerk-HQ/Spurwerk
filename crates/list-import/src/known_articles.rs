// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The articles that a list can name.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::TrackSystem;
use spwk_prices::api::ArticleKey;
use spwk_project::api::ArticleUse;
use spwk_project::api::Project;

/// An article under all its brands and numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownArticle {
    /// The brand that sells it now.
    pub brand: String,
    /// The number under which it does.
    pub number: String,
    /// Every brand and number that it ever had, this one first.
    pub keys: Vec<ArticleKey>,
}

impl KnownArticle {
    /// The article with these `numbers`, the present one first; `None` without any.
    #[must_use]
    pub fn new<'a>(numbers: impl IntoIterator<Item = (&'a str, &'a str)>) -> Option<Self> {
        let mut numbers = numbers.into_iter().peekable();
        let (brand, number) = *numbers.peek()?;
        Some(Self {
            brand: brand.to_owned(),
            number: number.to_owned(),
            keys: numbers
                .map(|(brand, number)| ArticleKey::new(brand, number))
                .collect(),
        })
    }
}

/// Every article of the Catalogue and of a Project, found under each of its numbers.
#[derive(Clone, Debug, Default)]
pub struct KnownArticles(BTreeMap<ArticleKey, Arc<KnownArticle>>);

impl KnownArticles {
    /// The articles of `catalogue`, the rail joiners of its track systems, and the articles that
    /// `project` uses. Of two articles with one number, the first counts.
    #[must_use]
    pub fn of(catalogue: &Catalogue, project: &Project) -> Self {
        let mut all = Self::default();
        let articles = catalogue.articles();
        for article in articles {
            let present = article.number();
            all.add(present, &article.numbers);
        }
        let systems = catalogue.published().iter().flat_map(|set| set.systems());
        for system in systems {
            for number in joiners(system) {
                all.insert(KnownArticle::new([(system.brand.as_str(), number)]));
            }
        }
        for article in project.used_articles() {
            match article {
                ArticleUse::Embedded(article) => all.add(article.number(), &article.numbers),
                ArticleUse::Referenced(reference) => all.add(reference.number.as_ref(), &[]),
                ArticleUse::Lost(_) => {}
            }
        }
        all
    }

    /// The article that ever was `number` of `brand`.
    #[must_use]
    pub fn find(&self, brand: &str, number: &str) -> Option<&Arc<KnownArticle>> {
        self.0.get(&ArticleKey::new(brand, number))
    }

    fn add(&mut self, present: Option<&ArticleNumber>, all: &[ArticleNumber]) {
        let others = all.iter().filter(|number| Some(*number) != present);
        let numbers = present.into_iter().chain(others);
        let numbers = numbers.map(|number| (number.brand.as_str(), number.number.as_str()));
        self.insert(KnownArticle::new(numbers));
    }

    fn insert(&mut self, article: Option<KnownArticle>) {
        let Some(article) = article.map(Arc::new) else {
            return;
        };
        for key in &article.keys {
            let known = self.0.entry(key.clone());
            known.or_insert_with(|| Arc::clone(&article));
        }
    }
}

fn joiners(system: &TrackSystem) -> impl Iterator<Item = &str> {
    let numbers = [&system.rail_joiner, &system.insulated_rail_joiner];
    let numbers = numbers.into_iter().filter_map(|number| number.known());
    numbers.map(String::as_str)
}
