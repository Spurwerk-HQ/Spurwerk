// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use crate::catalogue::TrackEntry;
use crate::plan::{ArticleRef, End, ImportPlan, Track, TrackSource};

/// How far the distances between the ends of a piece may differ from those of its article.
const SAME_SHAPE_TOLERANCE_MM: f64 = 0.5;

/// Whether a track piece was found among the Catalogue entries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArticleMatch {
    /// The piece names no article.
    Free,
    /// The entry with this number has the same article and the same shape.
    Found(usize),
    /// The entry with this number has the same article but another shape, so the piece keeps its
    /// own geometry.
    OtherShape(usize),
    /// No entry has the article.
    Missing,
}

/// Looks up the article of every track piece by manufacturer, article number and scale.
///
/// The result has one item per track of the plan. A parameter file may list an article number more
/// than once, so an entry of the same shape wins over the others.
#[must_use]
pub fn match_articles(plan: &ImportPlan, entries: &[TrackEntry]) -> Vec<ArticleMatch> {
    let mut by_article: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for (number, entry) in entries.iter().enumerate() {
        if let Some(article) = &entry.label.number
            && entry.label.scale.as_ref().is_none_or(|scale| *scale == plan.scale_name)
        {
            by_article.entry((&entry.label.brand, article)).or_default().push(number);
        }
    }
    plan.tracks
        .iter()
        .map(|track| match &track.source {
            TrackSource::Free => ArticleMatch::Free,
            TrackSource::Article(ArticleRef { brand, number, .. }) => by_article
                .get(&(brand.as_str(), number.as_str()))
                .map_or(ArticleMatch::Missing, |candidates| best(track, candidates, entries)),
        })
        .collect()
}

fn best(track: &Track, candidates: &[usize], entries: &[TrackEntry]) -> ArticleMatch {
    let has_same_shape = |number: &&usize| {
        entries.get(**number).is_some_and(|entry| is_same_shape(&track.ends, &entry.ends))
    };
    match (candidates.iter().find(has_same_shape), candidates.first()) {
        (Some(&number), _) => ArticleMatch::Found(number),
        (None, Some(&number)) => ArticleMatch::OtherShape(number),
        (None, None) => ArticleMatch::Missing,
    }
}

/// Compares two pieces by the distances between their ends, which no placement changes.
fn is_same_shape(placed: &[End], article: &[End]) -> bool {
    let (placed, article) = (end_distances(placed), end_distances(article));
    placed.len() == article.len()
        && placed.iter().zip(&article).all(|(a, b)| (a - b).abs() <= SAME_SHAPE_TOLERANCE_MM)
}

fn end_distances(ends: &[End]) -> Vec<f64> {
    let mut distances: Vec<f64> = ends
        .iter()
        .enumerate()
        .flat_map(|(number, first)| {
            ends.iter().skip(number + 1).map(|second| first.position.distance_mm(second.position))
        })
        .collect();
    distances.sort_by(f64::total_cmp);
    distances
}
