// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Articles.

use std::collections::BTreeMap;

use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use crate::article_id::ArticleId;
use crate::measures::Measures;
use crate::origin::Origin;
use crate::track_geometry::TrackGeometry;

/// Whether an article still carries a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberStatus {
    /// The article is sold under the number.
    Current,
    /// The article was sold under the number.
    Former,
}

/// A number of an article under one brand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleNumber {
    /// The brand on the packaging.
    pub brand: String,
    /// The number as the brand writes it.
    pub number: String,
    /// Whether it is still in use.
    pub status: NumberStatus,
}

/// A product in the Catalogue.
#[derive(Clone, Debug, PartialEq)]
pub struct Article {
    /// The ID that never changes.
    pub id: ArticleId,
    /// Its numbers, the preferred one first.
    pub numbers: Vec<ArticleNumber>,
    /// Its names by language tag.
    pub names: BTreeMap<String, String>,
    /// Where it comes from.
    pub origin: Origin,
    /// What makes it track.
    pub track: TrackArticle,
}

impl Article {
    /// The number to show, the first current one if there is any.
    #[must_use]
    pub fn number(&self) -> Option<&ArticleNumber> {
        self.numbers
            .iter()
            .find(|number| number.status == NumberStatus::Current)
            .or_else(|| self.numbers.first())
    }

    /// The name in `language`, in English or in any language, in this order.
    #[must_use]
    pub fn name(&self, language: &str) -> Option<&str> {
        self.names
            .get(language)
            .or_else(|| self.names.get("en"))
            .or_else(|| self.names.values().next())
            .map(String::as_str)
    }
}

/// The track of an article.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackArticle {
    /// The scale it is made for.
    pub scale: Scale,
    /// The distance between the rails.
    pub gauge: Length,
    /// The maker's measures.
    pub measures: Measures,
    /// The shape that the plan shows.
    pub geometry: TrackGeometry,
}
