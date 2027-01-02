// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a plan file says, as far as it is understood.

use std::collections::BTreeMap;

use spwk_geometry::api::Pose;

/// The number of an article, in the library of the program or among those of the plan itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ArticleNumber(pub(crate) u16);

/// The content of a plan file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Plan {
    pub(crate) objects: Vec<PlacedObject>,
    pub(crate) layers: Vec<PlanLayer>,
    /// The articles that exist in this plan only, such as cut flex track, lines and texts.
    pub(crate) own_articles: BTreeMap<ArticleNumber, OwnArticle>,
}

/// An article in its place.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlacedObject {
    pub(crate) article: ArticleNumber,
    /// The place of one of its ends, looking into the article.
    pub(crate) anchor: Pose,
    /// The number of that end, from 0.
    pub(crate) anchor_end: usize,
    /// The number of its layer, from 0.
    pub(crate) layer: usize,
    /// Whether it is hidden track, such as in a tunnel.
    pub(crate) is_hidden: bool,
    /// The height of its first end in millimetres.
    pub(crate) height: i16,
    /// With two ends the height of the second in millimetres, with more the grade from the first
    /// end on in per mille.
    pub(crate) far_height_or_grade: i16,
    /// For each end the number of the object that is joined there, from 0. What is no track has
    /// no ends.
    pub(crate) neighbours: Vec<Option<usize>>,
}

impl PlacedObject {
    /// Whether an end of it lies above or below the ground.
    pub(crate) const fn has_height(&self) -> bool {
        self.height != 0 || self.far_height_or_grade != 0
    }
}

/// A layer of the plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlanLayer {
    pub(crate) name: String,
    pub(crate) is_visible: bool,
}

/// An article that exists in one plan only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OwnArticle {
    pub(crate) name: String,
    /// The number of the maker's article that it was made of, or an empty text.
    pub(crate) number: String,
    /// How it is drawn, in the language that `own_drawing` reads.
    pub(crate) drawing: String,
}
