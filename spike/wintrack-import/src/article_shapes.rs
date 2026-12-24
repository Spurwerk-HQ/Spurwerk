// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;

use crate::plan::{ArticleId, ObjectNumber, PlacedObject, Plan};
use crate::pose::{self, Pose};

/// Two endpoints of a library article: from the first, the second is seen.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct EndpointPair {
    article: ArticleId,
    from: usize,
    to: usize,
}

/// The endpoint geometry of library articles, learnt from plans.
///
/// A plan stores only one endpoint of each piece. Where a neighbour is anchored at the joint, its
/// position reveals another endpoint; the median over all such joints is the article's geometry.
#[derive(Clone, Debug, Default)]
pub struct ArticleShapes {
    shapes: BTreeMap<EndpointPair, Pose>,
}

impl ArticleShapes {
    /// Learns the shapes from all joints of the plans.
    #[must_use]
    pub fn learn<'plan>(plans: impl IntoIterator<Item = &'plan Plan>) -> Self {
        let mut samples: BTreeMap<EndpointPair, Vec<Pose>> = BTreeMap::new();
        for plan in plans {
            for (number, object) in numbered(plan) {
                if plan.definition(object.article).is_none() {
                    collect_samples(plan, number, object, &mut samples);
                }
            }
        }
        let median = |(pair, poses): (EndpointPair, Vec<Pose>)| Some((pair, median_pose(&poses)?));
        Self {
            shapes: samples.into_iter().filter_map(median).collect(),
        }
    }

    /// The endpoint `to`, pointing out of the article, relative to an object anchored at `from`.
    #[must_use]
    pub fn endpoint(&self, article: ArticleId, from: usize, to: usize) -> Option<Pose> {
        let direct = |from, to| {
            self.shapes
                .get(&EndpointPair { article, from, to })
                .copied()
        };
        direct(from, to).or_else(|| {
            let first = EndpointPair {
                article,
                from,
                to: 0,
            };
            let last = EndpointPair {
                article,
                from,
                to: usize::MAX,
            };
            self.shapes
                .range(first..=last)
                .find_map(|(pair, via)| Some(via.reversed().place(direct(pair.to, to)?)))
        })
    }
}

/// The objects of a plan with their numbers.
pub(crate) fn numbered(plan: &Plan) -> impl Iterator<Item = (ObjectNumber, &PlacedObject)> {
    (1..=u16::MAX)
        .filter_map(ObjectNumber::new)
        .zip(&plan.objects)
}

/// The pose of an object's anchor, pointing into the object.
pub(crate) fn anchor_pose(object: &PlacedObject) -> Pose {
    Pose {
        x: object.x.into(),
        y: object.y.into(),
        heading: object.heading.into(),
    }
}

/// The endpoint of `neighbour` that is connected to `object`, if there is exactly one.
pub(crate) fn matching_endpoint(neighbour: &PlacedObject, object: ObjectNumber) -> Option<usize> {
    let mut matches = neighbour
        .connections
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == Some(object));
    let (endpoint, _) = matches.next()?;
    matches.next().is_none().then_some(endpoint)
}

/// The far end seen from the near end, turned into the near end seen from the far end.
pub(crate) fn seen_from_far_end(far_end: Pose) -> Pose {
    let near_end = Pose::default().reversed();
    far_end.reversed().relative(near_end)
}

fn collect_samples(
    plan: &Plan,
    number: ObjectNumber,
    object: &PlacedObject,
    samples: &mut BTreeMap<EndpointPair, Vec<Pose>>,
) {
    let from = usize::from(object.anchor);
    for (to, connection) in object.connections.iter().enumerate() {
        let neighbour = connection.and_then(|neighbour| plan.object(neighbour));
        let Some(neighbour) = neighbour.filter(|_| to != from) else {
            continue;
        };
        if matching_endpoint(neighbour, number) != Some(usize::from(neighbour.anchor)) {
            continue;
        }
        // The neighbour's anchor points into the neighbour and thus out of this object.
        let far_end = anchor_pose(object).relative(anchor_pose(neighbour));
        let article = object.article;
        samples
            .entry(EndpointPair { article, from, to })
            .or_default()
            .push(far_end);
        let mirrored = EndpointPair {
            article,
            from: to,
            to: from,
        };
        samples
            .entry(mirrored)
            .or_default()
            .push(seen_from_far_end(far_end));
    }
}

fn median_pose(poses: &[Pose]) -> Option<Pose> {
    let reference = poses.first()?.heading;
    let turn = median(
        poses
            .iter()
            .map(|pose| pose::normalize_angle(pose.heading - reference)),
    )?;
    Some(Pose {
        x: median(poses.iter().map(|pose| pose.x))?,
        y: median(poses.iter().map(|pose| pose.y))?,
        heading: pose::normalize_angle(reference + turn),
    })
}

fn median(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut values: Vec<f64> = values.collect();
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied()
}
