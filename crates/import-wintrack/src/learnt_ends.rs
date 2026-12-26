// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where the ends of an article lie, as the neighbours of its pieces reveal it.
//!
//! A plan tells the place of a single end of each piece. Where a neighbour has its own place at the
//! joint, that place is another end of the piece.

use std::collections::BTreeMap;

use glam::DVec2;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_shared_kernel::api::Angle;

use crate::joints::Joints;
use crate::plan::ArticleNumber;
use crate::plan::Plan;

/// Two ends of an article.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct EndPair {
    article: ArticleNumber,
    from: usize,
    to: usize,
}

/// For each known pair the second end, looking away from an article whose first end lies at the
/// origin and looks into it along the x axis.
#[derive(Clone, Debug, Default)]
pub(crate) struct LearntEnds(BTreeMap<EndPair, Pose>);

impl LearntEnds {
    /// Learns from every joint of the plan; the median evens out small gaps.
    pub(crate) fn of(plan: &Plan, joints: &Joints) -> Self {
        let mut samples: BTreeMap<EndPair, Vec<Pose>> = BTreeMap::new();
        for (piece, object) in plan.objects.iter().enumerate() {
            let (article, from) = (object.article, object.anchor_end);
            let into = placed_at(object.anchor).inverse();
            for to in (0..object.neighbours.len()).filter(|to| *to != from) {
                let Some(partner) = joints.partner(ImportedEnd { piece, end: to }) else {
                    continue;
                };
                let neighbour = plan.objects.get(partner.piece);
                let anchored = neighbour.filter(|other| other.anchor_end == partner.end);
                let Some(neighbour) = anchored else {
                    continue;
                };
                let far = into.pose(neighbour.anchor);
                let mut add = |from, to, end| {
                    let pair = EndPair { article, from, to };
                    samples.entry(pair).or_default().push(end);
                };
                add(from, to, far);
                add(to, from, seen_from(far));
            }
        }
        let learnt = samples.into_iter();
        let learnt = learnt.filter_map(|(pair, poses)| Some((pair, median_pose(&poses)?)));
        Self(learnt.collect())
    }

    /// The end `to` of an article whose end `from` lies at the origin, directly or by way of a
    /// third end.
    pub(crate) fn end(&self, article: ArticleNumber, from: usize, to: usize) -> Option<Pose> {
        let direct = |from, to| self.0.get(&EndPair { article, from, to }).copied();
        direct(from, to).or_else(|| {
            let pair = |to| EndPair { article, from, to };
            let mut known = self.0.range(pair(0)..=pair(usize::MAX));
            known.find_map(|(via, end)| {
                let next = direct(via.to, to)?;
                Some(placed_at(end.reversed()).pose(next))
            })
        })
    }
}

/// How an article lies whose first end is at `anchor`, looking into it.
pub(crate) fn placed_at(anchor: Pose) -> Placement {
    Placement::aligning(Pose::default(), anchor)
}

/// The end at the origin as the end `far` sees it.
pub(crate) fn seen_from(far: Pose) -> Pose {
    let back = Pose::default().reversed();
    placed_at(far.reversed()).inverse().pose(back)
}

fn median_pose(poses: &[Pose]) -> Option<Pose> {
    let first = poses.first()?.direction;
    let turn = median(poses.iter().map(|pose| {
        let turn = pose.direction - first;
        turn.normalised().radians()
    }))?;
    let position = DVec2::new(
        median(poses.iter().map(|pose| pose.position.x))?,
        median(poses.iter().map(|pose| pose.position.y))?,
    );
    let direction = first + Angle::from_radians(turn);
    Some(Pose::new(position, direction.normalised()))
}

fn median(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut values: Vec<f64> = values.collect();
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_far_end_sees_the_near_one() {
        let far = Pose::new(DVec2::new(100.0, 20.0), Angle::from_degrees(30.0));
        let near = seen_from(far);
        // An article that lies with its far end at the origin has its near end there.
        let back = placed_at(far.reversed()).pose(near);
        assert!(back.position.length() < 1e-9, "{back:?}");
        assert!((back.direction.degrees().abs() - 180.0).abs() < 1e-9);
        assert!(seen_from(near).position.distance(far.position) < 1e-9);
    }

    #[test]
    fn a_median_ignores_a_single_wrong_joint() {
        let at = |x, degrees| Pose::new(DVec2::new(x, 0.0), Angle::from_degrees(degrees));
        let median = median_pose(&[at(100.0, 179.0), at(180.0, 90.0), at(100.1, -179.5)]);
        let median = median.unwrap();
        assert!((median.position.x - 100.1).abs() < 1e-9);
        assert!(
            (median.direction.degrees() - 179.0).abs() < 1e-9,
            "{median:?}"
        );
    }
}
