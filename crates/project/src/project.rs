// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The state of a Project.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackGeometry;
use spwk_shared_kernel::api::ContentHash;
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
    pub(crate) attachments: BTreeMap<ContentHash, Attachment>,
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
    /// The most files of all notes. With the parts of a Project they stay below the most entries
    /// that its file can have.
    pub const MOST_ATTACHMENTS: usize = 900;
    /// The most bytes of the files of all notes, which leave room for the parts of a Project.
    pub const MOST_ATTACHED_BYTES: usize = 200 << 20;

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
            attachments: BTreeMap::new(),
        })
    }

    /// The Project with the contents of the files that its notes name.
    #[must_use]
    pub fn with_attachments(self, attachments: impl IntoIterator<Item = Attachment>) -> Self {
        let attachments = attachments.into_iter();
        Self {
            attachments: attachments.map(|one| (one.hash(), one)).collect(),
            ..self
        }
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

    /// The file with this content, which a note names or named since the Project was opened.
    #[must_use]
    pub fn attachment(&self, content: ContentHash) -> Option<&Attachment> {
        self.attachments.get(&content)
    }

    /// Whether there is room for more files beside those that notes name.
    #[must_use]
    pub(crate) fn takes_attachments(&self, more: &[Attachment]) -> bool {
        let all = self.used_attachments().chain(more);
        let sizes: BTreeMap<_, _> = all.map(|one| (one.hash(), one.content().len())).collect();
        sizes.len() <= Self::MOST_ATTACHMENTS
            && sizes.values().sum::<usize>() <= Self::MOST_ATTACHED_BYTES
    }

    /// The files that notes name, each content once.
    pub fn used_attachments(&self) -> impl Iterator<Item = &Attachment> {
        let used: BTreeSet<_> = self.track.files().collect();
        used.into_iter().filter_map(|file| self.attachment(file))
    }

    /// An article that the Project uses with everything about it, or `None` if `catalogue` lacks
    /// the version in use.
    #[must_use]
    pub fn whole_article<'a>(
        &'a self,
        id: ArticleId,
        catalogue: &'a Catalogue,
    ) -> Option<&'a Arc<Article>> {
        match self.article(id)? {
            ArticleUse::Embedded(article) => Some(article),
            ArticleUse::Referenced(reference) => catalogue.article_of(id, &reference.source),
            ArticleUse::Lost(_) => None,
        }
    }

    /// Whether `article` can be placed as it is, because the Project uses no other version of it.
    #[must_use]
    pub fn takes(&self, article: &Arc<Article>) -> bool {
        match self.article(article.id) {
            None | Some(ArticleUse::Lost(_)) => true,
            Some(known) => *known == ArticleUse::of(article),
        }
    }

    /// The version of `article` that can be placed: the one that the Project uses already, or
    /// `article` itself if it uses none. `None` if `catalogue` lacks the version in use.
    #[must_use]
    pub fn version_to_place(
        &self,
        article: &Arc<Article>,
        catalogue: &Catalogue,
    ) -> Option<Arc<Article>> {
        match self.article(article.id) {
            None | Some(ArticleUse::Lost(_)) => Some(Arc::clone(article)),
            Some(ArticleUse::Embedded(_) | ArticleUse::Referenced(_)) => {
                self.whole_article(article.id, catalogue).map(Arc::clone)
            }
        }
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
        Self {
            track: self.track.with_shapes(&self.shapes(catalogue)),
            ..self.clone()
        }
    }

    /// The shapes that `catalogue` holds for the articles that the Project only refers to.
    pub(crate) fn shapes(
        &self,
        catalogue: &Catalogue,
    ) -> impl Fn(Source) -> Option<Arc<TrackGeometry>> + use<> {
        let mut shapes: BTreeMap<ArticleId, Arc<TrackGeometry>> = BTreeMap::new();
        for article in self.articles.values() {
            if let ArticleUse::Referenced(reference) = article {
                let found = catalogue.article_of(reference.id, &reference.source);
                if let Some(found) = found {
                    shapes.insert(reference.id, Arc::new(found.track.geometry.clone()));
                }
            }
        }
        move |source| match source {
            Source::Article(article) => shapes.get(&article).map(Arc::clone),
            Source::Flex(_) | Source::Cut(_) | Source::Free => None,
        }
    }

    /// The third-party data that pieces need to have a shape, each version once.
    #[must_use]
    pub fn missing_sources(&self) -> Vec<&ThirdPartySource> {
        let pieces = self.track.pieces();
        let shapeless = pieces.filter(|piece| piece.geometry.is_none());
        let articles: BTreeSet<_> = shapeless
            .filter_map(|piece| piece.source.article())
            .collect();
        let mut sources = Vec::new();
        for article in articles.iter().filter_map(|id| self.articles.get(id)) {
            if let ArticleUse::Referenced(reference) = article
                && !sources.contains(&&reference.source)
            {
                sources.push(&reference.source);
            }
        }
        sources
    }

    /// The greatest ID in use.
    #[must_use]
    pub fn last_id(&self) -> ObjectId {
        self.track.last_id()
    }
}
