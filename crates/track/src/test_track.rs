// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Small plans for the tests of this crate.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;

use crate::connecting::Tolerance;
use crate::edit::Edit;
use crate::piece::Source;
use crate::placing::NewPiece;
use crate::plan::TrackPlan;
use crate::stock::Stock;

pub(crate) fn id(number: u64) -> ObjectId {
    ObjectId::new(number).unwrap()
}

pub(crate) fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

/// A line of `count` free straights of 100 mm along the x axis, numbered from 1.
pub(crate) fn line_of(count: u32) -> TrackPlan {
    let plan = TrackPlan::default();
    let layer = plan.layers()[0].id;
    let pieces = (0..count).map(|index| {
        let start = DVec2::new(f64::from(index) * 100.0, 0.0);
        let curve = Curve::between(start, start + DVec2::new(100.0, 0.0)).unwrap();
        NewPiece::free(curve, layer)
    });
    let edit = plan.place(pieces, id(1), Tolerance::default()).unwrap();
    let mut placed = plan.clone();
    placed.apply(&edit);
    placed
}

/// A turnout of 200 mm that diverges to the left by 15° after 20 mm.
pub(crate) fn turnout() -> TrackGeometry {
    turnout_to(Side::Left)
}

/// The turnout that diverges to side.
pub(crate) fn turnout_to(side: Side) -> TrackGeometry {
    turnout_measures(side).geometry().unwrap()
}

fn turnout_measures(side: Side) -> Measures {
    Measures::Turnout {
        length: Value::plain(mm(200.0)),
        lead: Value::plain(mm(20.0)),
        radius: Value::plain(mm(600.0)),
        angle: Value::plain(Angle::from_degrees(15.0)),
        side,
    }
}

fn article(key: u8, measures: Measures) -> Arc<Article> {
    let scale = Scale::new(87.0).unwrap();
    Arc::new(Article {
        id: ArticleId::from_random([key; 16]),
        numbers: Vec::new(),
        names: BTreeMap::new(),
        origin: Origin::Own,
        track: TrackArticle::derived(scale, mm(16.5), measures).unwrap(),
        replaced_by: None,
        sources: Vec::new(),
    })
}

/// The article of [`turnout`].
pub(crate) fn turnout_article() -> Arc<Article> {
    article(0, turnout_measures(Side::Left))
}

/// Straight articles of these lengths, each with an ID of its own.
pub(crate) fn straights(lengths: &[f64]) -> Vec<Arc<Article>> {
    let straight = |(key, length): (u8, &f64)| {
        let length = Value::plain(mm(*length));
        article(key, Measures::Straight { length })
    };
    (1..).zip(lengths).map(straight).collect()
}

pub(crate) fn stock_of(lengths: &[f64]) -> Stock {
    Stock::new(straights(lengths))
}

/// The plan with a run of straight articles from `start` on.
pub(crate) fn with_run(plan: &TrackPlan, start: DVec2, lengths: &[f64]) -> TrackPlan {
    let layer = plan.layers()[0].id;
    let mut at = start;
    let pieces: Vec<_> = straights(lengths)
        .iter()
        .map(|article| {
            let placement = Placement::new(at, Angle::ZERO);
            at.x += article.track.geometry.length().millimetres();
            NewPiece::of_article(article, placement, layer)
        })
        .collect();
    with(plan, pieces)
}

/// A loop whose first pieces are a run of straight articles from the origin on; the rest is free
/// track.
pub(crate) fn oval(lengths: &[f64]) -> TrackPlan {
    let plan = with_run(&TrackPlan::default(), DVec2::ZERO, lengths);
    let layer = plan.layers()[0].id;
    let total = mm(lengths.iter().sum());
    let half =
        |start: Pose| Curve::arc(start, mm(400.0), Side::Left, Angle::from_degrees(180.0)).unwrap();
    let end = Pose::new(DVec2::new(total.millimetres(), 0.0), Angle::ZERO);
    let right = half(end);
    let back = Curve::straight(right.end(), total).unwrap();
    let left = half(back.end());
    let rest = [right, back, left].map(|curve| NewPiece::free(curve, layer));
    let plan = with(&plan, rest);
    assert_eq!(plan.open_endpoints().count(), 0);
    plan
}

/// The plan after pieces were placed.
pub(crate) fn with(plan: &TrackPlan, pieces: impl IntoIterator<Item = NewPiece>) -> TrackPlan {
    let last = plan.pieces().map(|piece| piece.id).max();
    let next = last.map_or(id(1), |last| last.next().unwrap());
    let edit = plan.place(pieces, next, Tolerance::default()).unwrap();
    after(plan, &edit)
}

/// The plan after an edit.
pub(crate) fn after(plan: &TrackPlan, edit: &Edit) -> TrackPlan {
    let mut plan = plan.clone();
    plan.apply(edit);
    plan
}

/// A straight, a turnout after it and a straight at each of its other ends, numbered from 1.
pub(crate) fn fork() -> TrackPlan {
    let plan = TrackPlan::default();
    let layer = plan.layers()[0].id;
    let shape = turnout();
    let straight = |start: Pose| NewPiece::free(Curve::straight(start, mm(100.0)).unwrap(), layer);
    let ends: Vec<Pose> = shape.endpoints().to_vec();
    let entry = Pose::new(DVec2::new(-100.0, 0.0), Angle::ZERO);
    let pieces = vec![
        straight(entry),
        NewPiece {
            source: Source::Free,
            geometry: Arc::new(shape),
            placement: Placement::IDENTITY,
            layer,
            imported_as: None,
        },
        straight(ends[1]),
        straight(ends[2]),
    ];
    let edit = plan.place(pieces, id(1), Tolerance::default()).unwrap();
    let mut placed = plan.clone();
    placed.apply(&edit);
    placed
}
