// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Copying objects with the articles and the files that they use (R-TRK-20).

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Catalogue;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Clipping;

use crate::project::Project;

/// Copies of pieces that can be placed in any Project.
#[derive(Clone, Debug, PartialEq)]
pub struct Copied {
    /// The pieces.
    pub track: Clipping,
    /// Every article that they use.
    pub articles: Vec<Arc<Article>>,
    /// Every file that they name.
    pub attachments: Vec<Attachment>,
}

/// Why pieces cannot be copied.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CopyError {
    /// There is no piece, or one of them has no known shape.
    #[error("there is no piece with a known shape")]
    Shapeless,
    /// Neither the Project nor the Catalogue holds these articles.
    #[error("the pieces use articles that nothing holds")]
    UnknownArticles(BTreeSet<ArticleId>),
}

impl Project {
    /// Copies pieces with the articles that they use, from the Project or from `catalogue`.
    ///
    /// # Errors
    ///
    /// The error says what is missing for a copy.
    pub fn copy(
        &self,
        pieces: &BTreeSet<ObjectId>,
        catalogue: &Catalogue,
    ) -> Result<Copied, CopyError> {
        let track = self.track().clipping(pieces).ok_or(CopyError::Shapeless)?;
        let mut articles = Vec::new();
        let mut unknown = BTreeSet::new();
        for id in track.articles() {
            match self.whole_article(id, catalogue) {
                Some(article) => articles.push(Arc::clone(article)),
                None => {
                    unknown.insert(id);
                }
            }
        }
        if unknown.is_empty() {
            let files = track.files();
            let attachments = files.filter_map(|file| self.attachment(file).cloned());
            Ok(Copied {
                attachments: attachments.collect(),
                track,
                articles,
            })
        } else {
            Err(CopyError::UnknownArticles(unknown))
        }
    }
}
