// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts that a layout needs (R-BLD-1).

mod joiners;
mod stock;

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::TrackSystem;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Piece;
use spwk_track::api::Source;

use crate::article_use::ArticleUse;
use crate::parts::stock::stock_count;
use crate::project::Project;

/// What a part is.
#[derive(Clone, Debug, PartialEq)]
pub enum PartKind {
    /// Track that is laid as it is sold, or as parts cut from it.
    Article(ArticleUse),
    /// Track that is bent and cut on the layout.
    Flex(ArticleUse),
    /// Track that no article is chosen for.
    FreeTrack,
    /// A joiner that connects two rails of a track system, or of one that nobody knows.
    RailJoiner(Option<Arc<TrackSystem>>),
    /// A joiner that keeps two rails of such a system apart electrically.
    InsulatedRailJoiner(Option<Arc<TrackSystem>>),
}

impl PartKind {
    /// The article, if the part is one.
    #[must_use]
    pub const fn article(&self) -> Option<&ArticleUse> {
        match self {
            Self::Article(article) | Self::Flex(article) => Some(article),
            Self::FreeTrack | Self::RailJoiner(_) | Self::InsulatedRailJoiner(_) => None,
        }
    }

    /// The track system that a joiner belongs to.
    #[must_use]
    pub fn system(&self) -> Option<&TrackSystem> {
        match self {
            Self::RailJoiner(system) | Self::InsulatedRailJoiner(system) => system.as_deref(),
            Self::Article(_) | Self::Flex(_) | Self::FreeTrack => None,
        }
    }

    /// The brand that sells the part.
    #[must_use]
    pub fn brand(&self) -> Option<&str> {
        let article = self.article().and_then(ArticleUse::number);
        let system = self.system().map(|system| &system.brand);
        article
            .map(|number| &number.brand)
            .or(system)
            .map(String::as_str)
    }

    /// The number under which the brand sells the part, if it is known.
    #[must_use]
    pub fn number(&self) -> Option<&str> {
        let number = match self {
            Self::Article(article) | Self::Flex(article) => &article.number()?.number,
            Self::RailJoiner(system) => system.as_ref()?.rail_joiner.known()?,
            Self::InsulatedRailJoiner(system) => system.as_ref()?.insulated_rail_joiner.known()?,
            Self::FreeTrack => return None,
        };
        Some(number)
    }

    /// Every brand and number under which the part is or was sold, the present ones first.
    #[must_use]
    pub fn names(&self) -> Vec<(&str, &str)> {
        let present = self.brand().zip(self.number());
        let numbers = match self.article() {
            Some(ArticleUse::Embedded(article)) => article.numbers.as_slice(),
            Some(ArticleUse::Referenced(_) | ArticleUse::Lost(_)) | None => &[],
        };
        let numbers = numbers.iter();
        let numbers = numbers.map(|number| (number.brand.as_str(), number.number.as_str()));
        let others = numbers.filter(|name| Some(*name) != present);
        present.into_iter().chain(others).collect()
    }
}

/// One line of a parts list.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// What it is.
    pub kind: PartKind,
    /// How many the layout needs, or `None` if that cannot be told.
    pub quantity: Option<usize>,
    /// How much track is laid of it, for track that is cut to length.
    pub length: Option<Length>,
}

/// The pieces of one article.
#[derive(Debug, Default)]
struct Laid<'a> {
    whole: usize,
    flex: Vec<&'a Piece>,
    cut: Vec<&'a Piece>,
}

impl Project {
    /// The parts that the pieces need which `takes` accepts: the articles by brand and number, track
    /// without an article, and the joiners of the joints between those pieces.
    #[must_use]
    pub fn parts(&self, catalogue: &Catalogue, takes: impl Fn(&Piece) -> bool) -> Vec<Part> {
        let mut by_article: BTreeMap<ArticleId, Laid<'_>> = BTreeMap::new();
        let mut free = Vec::new();
        for piece in self.track().pieces().filter(|piece| takes(piece)) {
            let Some(article) = piece.source.article() else {
                free.push(piece.as_ref());
                continue;
            };
            let laid = by_article.entry(article).or_default();
            match piece.source {
                Source::Flex(_) => laid.flex.push(piece),
                Source::Cut(_) => laid.cut.push(piece),
                Source::Article(_) | Source::Free => laid.whole += 1,
            }
        }
        let articles = by_article.into_iter();
        let articles = articles.map(|(id, laid)| {
            let article = self.article(id).cloned();
            article_part(article.unwrap_or(ArticleUse::Lost(id)), &laid)
        });
        let mut parts: Vec<_> = articles.collect();
        parts.sort_by(|one, other| sort_key(one).cmp(&sort_key(other)));
        parts.extend((!free.is_empty()).then(|| Part {
            kind: PartKind::FreeTrack,
            quantity: None,
            length: total_length(&free),
        }));
        parts.extend(joiners::joiners(self, catalogue, takes));
        parts
    }
}

fn article_part(article: ArticleUse, laid: &Laid<'_>) -> Part {
    let sold = sold_length(&article);
    if laid.flex.is_empty() {
        let quantity = pieces_to_buy(&laid.cut, sold).map(|cut| laid.whole + cut);
        return Part {
            kind: PartKind::Article(article),
            quantity,
            length: None,
        };
    }
    let length = total_length(&laid.flex);
    let quantity = pieces_to_buy(&laid.flex, sold);
    Part {
        kind: PartKind::Flex(article),
        quantity,
        length,
    }
}

/// How many pieces of the length `sold` the `cuts` are made of, or `None` if that cannot be told.
fn pieces_to_buy(cuts: &[&Piece], sold: Option<Length>) -> Option<usize> {
    if cuts.is_empty() {
        return Some(0);
    }
    total_length(cuts)?;
    stock_count(cuts.iter().map(|piece| piece.length()), sold?)
}

/// The length of all `pieces`, or `None` if the shape of one is missing.
fn total_length(pieces: &[&Piece]) -> Option<Length> {
    let is_known = pieces.iter().all(|piece| piece.geometry.is_some());
    is_known.then(|| pieces.iter().map(|piece| piece.length()).sum())
}

fn sold_length(article: &ArticleUse) -> Option<Length> {
    let ArticleUse::Embedded(article) = article else {
        return None;
    };
    match &article.track.measures {
        Measures::Flex { length } => length.known().copied(),
        Measures::Straight { .. } | _ => Some(article.track.geometry.length()),
    }
}

/// Sorts articles by brand and number, those without a number last.
fn sort_key(part: &Part) -> (bool, Option<(&str, &str)>, Option<ArticleId>) {
    let article = part.kind.article();
    let number = article.and_then(ArticleUse::number);
    let number =
        number.map(|ArticleNumber { brand, number, .. }| (brand.as_str(), number.as_str()));
    (number.is_none(), number, article.map(ArticleUse::id))
}

#[cfg(test)]
mod tests;
