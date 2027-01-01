// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines and the sleepers that show one curve of track.

use std::iter;

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Cover;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

use crate::detail::SLEEPER_PITCH;
use crate::points_left::PointsLeft;
use crate::track_dashes::track_dashes;

/// How far the drawn lines may leave the curves, in millimetres.
const CENTRE_LINE_TOLERANCE: Length = Length::from_millimetres(0.5);
const RAIL_TOLERANCE: f64 = 0.02;
/// The distance of the edges of a roadbed or a bridge from the middle of the track, and a dash of
/// hidden track with the gap after it, as shares of the gauge.
pub(crate) const EDGE: f64 = 1.1;
const RAIL_DASH: f64 = 1.5;
const CENTRE_LINE_DASH: f64 = 6.0;
/// The gauge that the dashes of track of an unknown gauge go by, in millimetres.
const USUAL_GAUGE: f64 = 10.0;
/// The most parts that one curve is drawn with.
const MOST_PARTS: f64 = 4_096.0;
/// The most parts of a curve once the plan has used up its points.
const MOST_ROUGH_PARTS: f64 = 8.0;

/// What is drawn of a curve of track.
#[derive(Debug)]
pub(crate) struct TrackCourse {
    /// The parts of the centre line, which is whole unless the track is hidden.
    pub(crate) centre: Vec<Vec<DVec2>>,
    /// The parts of both rails, or of the centre line again if the gauge is not known.
    pub(crate) rails: Vec<Vec<DVec2>>,
    /// The edges of what the track lies on.
    pub(crate) edges: Vec<Vec<DVec2>>,
    /// The middles of the sleepers.
    pub(crate) sleepers: Vec<Pose>,
}

impl TrackCourse {
    /// The course of `curve` and how many points it takes of `left`: fine if there are enough, else
    /// rough, which takes none.
    pub(crate) fn within(
        left: &mut PointsLeft,
        curve: &Curve,
        gauge: Option<f64>,
        bed: TrackBed,
    ) -> (Self, usize) {
        if !left.is_used_up() {
            let fine = Self::fine(curve, gauge, bed);
            let points = fine.points();
            if left.take(points) {
                return (fine, points);
            }
        }
        (Self::rough(curve, gauge, bed), 0)
    }

    /// How many points and sleepers it has.
    fn points(&self) -> usize {
        let lines = [&self.centre, &self.rails, &self.edges];
        let points = lines.into_iter().flatten().map(Vec::len);
        points.sum::<usize>() + self.sleepers.len()
    }

    fn fine(curve: &Curve, gauge: Option<f64>, bed: TrackBed) -> Self {
        let points = curve.polyline(CENTRE_LINE_TOLERANCE);
        let dash = gauge.unwrap_or(USUAL_GAUGE) * CENTRE_LINE_DASH;
        let centre = covered(points, bed.cover, dash);
        let Some(gauge) = gauge else {
            return Self::without_gauge(centre);
        };
        let poses = evenly(curve, rail_parts(curve, gauge), 0.0);
        let rails = [gauge / 2.0, -gauge / 2.0].into_iter();
        let rails = rails.flat_map(|side| {
            let rail = beside(&poses, side);
            covered(rail, bed.cover, gauge * RAIL_DASH)
        });
        let has_sleepers = bed.sleepers != Sleepers::Covered && bed.cover != Cover::Hidden;
        Self {
            centre,
            rails: rails.collect(),
            edges: edges(&poses, gauge, bed.support),
            sleepers: if has_sleepers {
                sleepers_along(curve, gauge)
            } else {
                Vec::new()
            },
        }
    }

    /// Whole lines of a few parts, without sleepers.
    fn rough(curve: &Curve, gauge: Option<f64>, bed: TrackBed) -> Self {
        let parts = rail_parts(curve, gauge.unwrap_or(USUAL_GAUGE));
        let poses = evenly(curve, parts.min(MOST_ROUGH_PARTS), 0.0);
        let centre = vec![beside(&poses, 0.0)];
        let Some(gauge) = gauge else {
            return Self::without_gauge(centre);
        };
        let rails = [gauge / 2.0, -gauge / 2.0];
        Self {
            centre,
            rails: rails.map(|side| beside(&poses, side)).into(),
            edges: edges(&poses, gauge, bed.support),
            sleepers: Vec::new(),
        }
    }

    fn without_gauge(centre: Vec<Vec<DVec2>>) -> Self {
        Self {
            rails: centre.clone(),
            centre,
            edges: Vec::new(),
            sleepers: Vec::new(),
        }
    }
}

/// A line of track, in dashes if the track is hidden.
fn covered(line: Vec<DVec2>, cover: Cover, dash: f64) -> Vec<Vec<DVec2>> {
    match cover {
        Cover::Open => vec![line],
        Cover::Hidden => track_dashes(&line, dash),
    }
}

/// The edges of what track of `gauge` lies on, if it has any.
fn edges(poses: &[Pose], gauge: f64, support: Support) -> Vec<Vec<DVec2>> {
    match support {
        Support::Ground => Vec::new(),
        Support::Roadbed | Support::Bridge => {
            let sides = [gauge * EDGE, -gauge * EDGE];
            sides.map(|side| beside(poses, side)).into()
        }
    }
}

/// The line `side` millimetres to the left of `poses`.
fn beside(poses: &[Pose], side: f64) -> Vec<DVec2> {
    let side = Length::from_millimetres(side);
    let points = poses.iter().map(|pose| pose.shifted(side).position);
    points.collect()
}

/// In how many parts both rails of `curve` look round.
fn rail_parts(curve: &Curve, gauge: f64) -> f64 {
    let bend = curve.tightest().radians_per_millimetre().abs();
    let length = curve.length().millimetres();
    // A chord of an arc of radius r with the height h is as long as √(8rh).
    let radius = bend.recip() + gauge / 2.0;
    let chord = (8.0 * radius * RAIL_TOLERANCE).sqrt();
    let angle = chord / radius;
    let parts = (length * bend / angle).ceil();
    let parts = if parts.is_finite() { parts } else { 1.0 };
    parts.clamp(1.0, MOST_PARTS)
}

/// The middles of the sleepers of `curve`.
fn sleepers_along(curve: &Curve, gauge: f64) -> Vec<Pose> {
    let count = (curve.length().millimetres() / (gauge * SLEEPER_PITCH)).round();
    let count = count.clamp(1.0, MOST_PARTS);
    let mut middles = evenly(curve, count, 0.5);
    middles.pop();
    middles
}

/// The poses at the ends of `parts` equal parts, moved on by `share` of a part.
fn evenly(curve: &Curve, parts: f64, share: f64) -> Vec<Pose> {
    let step = curve.length().millimetres() / parts;
    iter::successors(Some(share), |place| Some(place + 1.0))
        .take_while(|place| *place <= parts + share)
        .map(|place| curve.pose_at(Length::from_millimetres(place * step)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_without_points_left_is_drawn_roughly() {
        let curve = Curve::between(DVec2::ZERO, DVec2::new(1e4, 0.0)).unwrap();
        let hidden = TrackBed {
            cover: Cover::Hidden,
            ..TrackBed::default()
        };
        for bed in [TrackBed::default(), hidden] {
            let mut left = PointsLeft::default();
            let (fine, taken) = TrackCourse::within(&mut left, &curve, Some(16.5), bed);
            assert_eq!(fine.points(), taken);
            assert!(taken > 1_000, "{taken}");
            while !left.is_used_up() {
                left.take(1_000_000);
            }
            let (rough, taken) = TrackCourse::within(&mut left, &curve, Some(16.5), bed);
            assert_eq!(taken, 0);
            let lines = [rough.centre.len(), rough.rails.len(), rough.sleepers.len()];
            assert_eq!(lines, [1, 2, 0]);
            assert_eq!(rough.points(), 6);
        }
    }
}
