// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finds imported pieces in the Catalogue.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::TrackGeometry;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::ImportedAs;

use crate::article_fit;
use crate::article_fit::ArticleFit;

/// How far two scales may differ and still be one, as a share, since H0 is 1:87 and 1:87.1.
const SAME_SCALE: f64 = 0.02;

/// What the Catalogue knows of an imported piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Recognition {
    /// The article has the same shape, so the piece refers to it.
    Article(ArticleId),
    /// The article with this number has another shape, so the piece is free track.
    OtherShape,
    /// No article has the number in this scale, so the piece is free track.
    Unknown,
    /// The file names no article, so the piece is free track.
    Nameless,
}

/// Finds pieces in the Catalogue and remembers what it found.
pub(crate) struct Matcher<'a> {
    catalogue: &'a Catalogue,
    /// The articles by what a file calls them.
    known: BTreeMap<Arc<ImportedAs>, Vec<Arc<Article>>>,
    pub(crate) used: BTreeMap<ArticleId, Arc<Article>>,
    /// The shapes of the articles in use, shared by their pieces.
    shapes: BTreeMap<ArticleId, Arc<TrackGeometry>>,
}

impl<'a> Matcher<'a> {
    pub(crate) const fn new(catalogue: &'a Catalogue) -> Self {
        Self {
            catalogue,
            known: BTreeMap::new(),
            used: BTreeMap::new(),
            shapes: BTreeMap::new(),
        }
    }

    /// Finds `piece`, which is called `label`, and how its article lies.
    pub(crate) fn recognise(
        &mut self,
        piece: &ImportedPiece,
        label: Option<&Arc<ImportedAs>>,
    ) -> (Recognition, Option<(ArticleFit, Arc<TrackGeometry>)>) {
        let Some(label) = label.filter(|label| !label.number.is_empty()) else {
            return (Recognition::Nameless, None);
        };
        let catalogue = self.catalogue;
        let known = self.known.entry(Arc::clone(label));
        let articles = known.or_insert_with(|| articles_with(catalogue, label));
        let mut articles = articles
            .iter()
            .filter(|article| is_same_scale(piece.scale, article.track.scale))
            .peekable();
        if articles.peek().is_none() {
            return (Recognition::Unknown, None);
        }
        let mut fits = articles.filter_map(|article| {
            Some((
                article,
                article_fit::fit(&piece.shape, &article.track.geometry)?,
            ))
        });
        let Some((article, fit)) = fits.next() else {
            return (Recognition::OtherShape, None);
        };
        let shape = self.shapes.entry(article.id);
        let shape = shape.or_insert_with(|| Arc::new(article.track.geometry.clone()));
        self.used.insert(article.id, Arc::clone(article));
        let recognition = Recognition::Article(article.id);
        (recognition, Some((fit, Arc::clone(shape))))
    }
}

fn articles_with(catalogue: &Catalogue, label: &ImportedAs) -> Vec<Arc<Article>> {
    let has_brand = |article: &&Arc<Article>| {
        article.numbers.iter().any(|number| {
            number.number.eq_ignore_ascii_case(&label.number)
                && number.brand.eq_ignore_ascii_case(&label.brand)
        })
    };
    let articles = catalogue.with_number(&label.number).filter(has_brand);
    articles.map(Arc::clone).collect()
}

/// Whether the scales are one; a scale that is not known agrees with every other.
fn is_same_scale(piece: Option<Scale>, article: Scale) -> bool {
    piece.is_none_or(|piece| (piece.ratio() / article.ratio() - 1.0).abs() <= SAME_SCALE)
}
