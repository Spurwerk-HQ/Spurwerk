// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The articles that a Project uses.

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;

/// What a Project keeps of an article it uses (R-LIB-6).
#[derive(Clone, Debug, PartialEq)]
pub enum ArticleUse {
    /// The article itself, so that a change of the Catalogue does not reach the Project.
    Embedded(Arc<Article>),
    /// A reference to third-party data.
    Referenced(ArticleReference),
    /// Only the ID, because the file lost the rest.
    Lost(ArticleId),
}

/// What names an article of third-party data without holding anything of it (ADR-0020 rule 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleReference {
    /// The ID of the article.
    pub id: ArticleId,
    /// The number to look for in the user's own installation.
    pub number: Option<ArticleNumber>,
    /// The data that holds it.
    pub source: ThirdPartySource,
}

impl ArticleUse {
    /// What a Project keeps of `article`.
    #[must_use]
    pub fn of(article: &Arc<Article>) -> Self {
        match &article.origin {
            Origin::Own | Origin::Bundled { .. } => Self::Embedded(Arc::clone(article)),
            Origin::ThirdParty(source) => Self::Referenced(ArticleReference {
                id: article.id,
                number: article.number().cloned(),
                source: source.clone(),
            }),
        }
    }

    /// The number of the article, if it is known.
    #[must_use]
    pub fn number(&self) -> Option<&ArticleNumber> {
        match self {
            Self::Embedded(article) => article.number(),
            Self::Referenced(reference) => reference.number.as_ref(),
            Self::Lost(_) => None,
        }
    }

    /// The ID of the article.
    #[must_use]
    pub fn id(&self) -> ArticleId {
        match self {
            Self::Embedded(article) => article.id,
            Self::Referenced(reference) => reference.id,
            Self::Lost(id) => *id,
        }
    }
}
