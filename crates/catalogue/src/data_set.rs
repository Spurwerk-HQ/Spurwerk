// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts of the Catalogue that are added and removed as a whole.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::article::Article;
use crate::ids::ArticleId;
use crate::ids::DataSetId;
use crate::origin::ThirdPartySource;

/// The articles that were read from one file of another program (ADR-0054 rule 10).
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedSet {
    source: ThirdPartySource,
    articles: BTreeMap<ArticleId, Arc<Article>>,
}

impl ImportedSet {
    /// The articles that come from `source`. Of two with one ID the first counts.
    #[must_use]
    pub fn new(source: ThirdPartySource, articles: impl IntoIterator<Item = Article>) -> Self {
        let mut known = BTreeMap::new();
        for article in articles {
            known.entry(article.id).or_insert_with(|| Arc::new(article));
        }
        Self {
            source,
            articles: known,
        }
    }

    /// The ID, which the same file always gives.
    #[must_use]
    pub fn id(&self) -> DataSetId {
        DataSetId::imported(&self.source.tool, &self.source.version)
    }

    /// Where the articles come from.
    #[must_use]
    pub const fn source(&self) -> &ThirdPartySource {
        &self.source
    }

    /// The articles in the order of their IDs.
    pub fn articles(&self) -> impl ExactSizeIterator<Item = &Arc<Article>> {
        self.articles.values()
    }

    /// The article with this ID.
    #[must_use]
    pub fn article(&self, id: ArticleId) -> Option<&Arc<Article>> {
        self.articles.get(&id)
    }

    /// Whether both are versions of one collection.
    #[must_use]
    pub fn is_version_of(&self, other: &Self) -> bool {
        let (one, other) = (&self.source, &other.source);
        one.tool == other.tool && one.collection == other.collection
    }
}
