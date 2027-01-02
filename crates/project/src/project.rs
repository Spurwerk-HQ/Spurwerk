// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The state of a Project.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::TrackGeometry;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Source;
use spwk_track::api::TrackPlan;

use crate::article_use::ArticleUse;
use crate::settings::ProjectSettings;

/// One layout with everything planned for it. A clone is a cheap snapshot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub(crate) settings: ProjectSettings,
    pub(crate) articles: BTreeMap<ArticleId, ArticleUse>,
    pub(crate) track: TrackPlan,
}

/// Why parts make no Project.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ProjectError {
    /// A piece uses an article that the Project does not list.
    #[error("a piece uses an article that the Project does not list")]
    UnknownArticle,
}

impl Project {
    /// Puts a Project together from its parts, as a file holds them.
    ///
    /// # Errors
    ///
    /// Returns an error if a piece uses an article that is not among `articles`.
    pub fn from_parts(
        settings: ProjectSettings,
        articles: impl IntoIterator<Item = ArticleUse>,
        track: TrackPlan,
    ) -> Result<Self, ProjectError> {
        let articles: BTreeMap<_, _> = articles
            .into_iter()
            .map(|article| (article.id(), article))
            .collect();
        let has_all = track
            .pieces()
            .filter_map(|piece| piece.source.article())
            .all(|article| articles.contains_key(&article));
        if !has_all {
            return Err(ProjectError::UnknownArticle);
        }
        Ok(Self {
            settings,
            articles,
            track,
        })
    }

    /// What the user decided for the whole Project.
    #[must_use]
    pub const fn settings(&self) -> &ProjectSettings {
        &self.settings
    }

    /// The track plan.
    #[must_use]
    pub const fn track(&self) -> &TrackPlan {
        &self.track
    }

    /// An article that the Project uses or used since it was opened.
    #[must_use]
    pub fn article(&self, id: ArticleId) -> Option<&ArticleUse> {
        self.articles.get(&id)
    }

    /// The articles that a piece uses.
    pub fn used_articles(&self) -> impl Iterator<Item = &ArticleUse> {
        let pieces = self.track.pieces();
        let used: BTreeSet<_> = pieces.filter_map(|piece| piece.source.article()).collect();
        self.articles
            .values()
            .filter(move |article| used.contains(&article.id()))
    }

    /// The Project with the shapes that `catalogue` holds for the articles it only refers to. A
    /// piece of an article that is missing there, or is there in another version, stays without.
    #[must_use]
    pub fn resolved(&self, catalogue: &Catalogue) -> Self {
        let mut shapes: BTreeMap<ArticleId, Arc<TrackGeometry>> = BTreeMap::new();
        for article in self.articles.values() {
            if let ArticleUse::Referenced(reference) = article {
                let found = catalogue.article(reference.id);
                let same = found.filter(|found| ArticleUse::of(found) == *article);
                if let Some(found) = same {
                    shapes.insert(reference.id, Arc::new(found.track.geometry.clone()));
                }
            }
        }
        Self {
            track: self.track.with_shapes(|source| match source {
                Source::Article(article) => shapes.get(&article).map(Arc::clone),
                Source::Flex(_) | Source::Free => None,
            }),
            ..self.clone()
        }
    }

    /// The greatest ID in use.
    #[must_use]
    pub fn last_id(&self) -> ObjectId {
        self.track.last_id()
    }
}
