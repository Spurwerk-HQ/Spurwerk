// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use crate::plan::{ArticleRef, DrawingUse, ImportPlan, TrackKind, TrackSource};

/// The counts a preview shows before the import changes anything.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportSummary {
    /// Track pieces per kind.
    pub tracks: BTreeMap<TrackKind, usize>,
    /// Track articles with the number of pieces.
    pub track_articles: BTreeMap<ArticleRef, usize>,
    /// Drawings per use.
    pub drawings: BTreeMap<DrawingUse, usize>,
    /// Hidden track pieces.
    pub hidden_tracks: usize,
    /// Ends with a height.
    pub heights: usize,
    /// Ends without a neighbour.
    pub open_ends: usize,
}

impl ImportSummary {
    /// Counts what a plan holds.
    #[must_use]
    pub fn new(plan: &ImportPlan) -> Self {
        let mut summary = Self::default();
        let mut ends = 0;
        for track in &plan.tracks {
            *summary.tracks.entry(track.kind).or_default() += 1;
            if let TrackSource::Article(article) = &track.source {
                *summary.track_articles.entry(article.clone()).or_default() += 1;
            }
            summary.hidden_tracks += usize::from(track.is_hidden);
            summary.heights += track.ends.iter().filter(|end| end.height_mm.is_some()).count();
            ends += track.ends.len();
        }
        for drawing in &plan.drawings {
            *summary.drawings.entry(drawing.purpose).or_default() += 1;
        }
        summary.open_ends = ends.saturating_sub(plan.joints.len() * 2);
        summary
    }
}
