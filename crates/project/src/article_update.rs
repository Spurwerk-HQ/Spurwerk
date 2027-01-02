// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Other versions that the Catalogue offers of the articles in use (R-LIB-6).

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_track::api::ArticleShapes;
use spwk_track::api::Connection;

use crate::article_use::ArticleUse;
use crate::project::Project;

/// An article that the Project uses in another version than the Catalogue offers.
#[derive(Clone, Debug, PartialEq)]
pub struct ArticleUpdate {
    /// The version in use, or `None` if neither the Project nor the Catalogue holds it.
    pub used: Option<Arc<Article>>,
    /// The version that the Catalogue offers.
    pub offered: Arc<Article>,
}

impl Project {
    /// The articles of placed pieces that `catalogue` offers in another version, in the order of
    /// their IDs.
    #[must_use]
    pub fn article_updates(&self, catalogue: &Catalogue) -> Vec<ArticleUpdate> {
        let updates = self.used_articles().filter_map(|used| {
            let offered = catalogue.article(used.id())?;
            (*used != ArticleUse::of(offered)).then(|| ArticleUpdate {
                used: self.whole_article(used.id(), catalogue).cloned(),
                offered: Arc::clone(offered),
            })
        });
        updates.collect()
    }

    /// The joints that come apart when the pieces of `articles` take these versions.
    #[must_use]
    pub fn joints_lost_to<'a>(
        &self,
        articles: impl IntoIterator<Item = &'a Arc<Article>>,
    ) -> Vec<Connection> {
        let tolerance = self.settings().tolerance();
        self.track()
            .parted_by_exchange(&shapes_of(articles), tolerance)
    }
}

/// The shapes that `articles` give their pieces.
pub(crate) fn shapes_of<'a>(articles: impl IntoIterator<Item = &'a Arc<Article>>) -> ArticleShapes {
    let shapes = articles
        .into_iter()
        .map(|article| (article.id, Arc::new(article.track.geometry.clone())));
    shapes.collect()
}
