// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The steps of the history of a Project.

use std::collections::BTreeMap;
use std::mem;
use std::sync::Arc;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::TrackGeometry;
use spwk_track::api::Edit;
use spwk_track::api::Source;

use crate::article_use::ArticleUse;
use crate::edit_summary::EditSummary;
use crate::project::Project;
use crate::settings::ProjectSettings;

/// An edit that is done or undone as one.
#[derive(Clone, Debug)]
pub(crate) struct Step {
    pub(crate) number: u64,
    pub(crate) summary: EditSummary,
    pub(crate) changes: Changes,
}

/// What an edit changes.
#[derive(Clone, Debug, Default)]
pub(crate) struct Changes {
    pub(crate) settings: Option<BothSides<ProjectSettings>>,
    /// The articles that the Project uses in another version afterwards.
    pub(crate) articles: Vec<BothSides<ArticleUse>>,
    pub(crate) track: Edit,
}

/// The state on both sides of an edit.
#[derive(Clone, Debug)]
pub(crate) struct BothSides<T> {
    pub(crate) before: T,
    pub(crate) after: T,
}

/// Which end of the history a run of steps leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Past,
    Future,
}

impl From<Edit> for Changes {
    fn from(track: Edit) -> Self {
        Self {
            track,
            ..Self::default()
        }
    }
}

impl Changes {
    pub(crate) const fn is_empty(&self) -> bool {
        self.settings.is_none() && self.articles.is_empty() && self.track.is_empty()
    }

    /// Makes the changes in `project`, which is in the state before them.
    pub(crate) fn apply(&self, project: &mut Project) {
        if let Some(settings) = &self.settings {
            project.settings = settings.after.clone();
        }
        for article in &self.articles {
            let after = article.after.clone();
            project.articles.insert(after.id(), after);
        }
        project.track.apply(&self.track);
    }

    /// Takes the changes back in `project`; returns how that changes the track.
    pub(crate) fn revert(&self, project: &mut Project) -> Edit {
        if let Some(settings) = &self.settings {
            project.settings = settings.before.clone();
        }
        for article in &self.articles {
            let before = article.before.clone();
            project.articles.insert(before.id(), before);
        }
        let track = self.track.clone().reversed();
        project.track.apply(&track);
        track
    }
}

/// The articles of a Project in the version that it uses.
pub(crate) type Articles = BTreeMap<ArticleId, ArticleUse>;

/// The shapes that `catalogue` holds for those of `articles` that are only references.
pub(crate) fn shapes(
    articles: &Articles,
    catalogue: &Catalogue,
) -> impl Fn(Source) -> Option<Arc<TrackGeometry>> + use<> {
    let mut shapes: BTreeMap<ArticleId, Arc<TrackGeometry>> = BTreeMap::new();
    for article in articles.values() {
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

/// Gives the pieces of `steps` that have no shape the one that `catalogue` holds for the version in
/// use at their time. The last of the steps is the nearest to now, when `articles` are in use.
pub(crate) fn resolve(
    steps: &mut [Step],
    direction: Direction,
    mut articles: Articles,
    catalogue: &Catalogue,
) {
    let mut near = shapes(&articles, catalogue);
    for step in steps.iter_mut().rev() {
        let changes = &mut step.changes;
        for article in &changes.articles {
            let far = match direction {
                Direction::Past => &article.before,
                Direction::Future => &article.after,
            };
            articles.insert(far.id(), far.clone());
        }
        let track = mem::take(&mut changes.track);
        changes.track = if changes.articles.is_empty() {
            track.with_shapes(&near, &near)
        } else {
            let far = shapes(&articles, catalogue);
            let track = match direction {
                Direction::Past => track.with_shapes(&far, &near),
                Direction::Future => track.with_shapes(&near, &far),
            };
            near = far;
            track
        };
    }
}
