// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which article looks like the mirror image of another (R-TRK-14).

use std::cmp::Ordering;
use std::sync::Arc;

use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::article::Article;
use crate::catalogue::Catalogue;
use crate::track_geometry::EndpointIndex;
use crate::track_geometry::Route;
use crate::track_geometry::TrackGeometry;

/// How far a left and a right article may differ, which data sets round on their own.
const GAP: Length = Length::from_millimetres(0.5);
const KINK: Angle = Angle::from_degrees(0.5);

/// How a shape has to lie to look like the mirror image of another.
#[derive(Clone, Debug, PartialEq)]
pub struct MirrorImage {
    /// The placement of the shape, without a mirror, that covers the other one mirrored at its x
    /// axis.
    pub placement: Placement,
    /// For each endpoint of the other shape the one that takes its place.
    ends: Vec<EndpointIndex>,
}

impl MirrorImage {
    /// The endpoint that takes the place of `end`.
    #[must_use]
    pub fn end(&self, end: EndpointIndex) -> Option<EndpointIndex> {
        self.ends.get(end.0).copied()
    }
}

impl TrackGeometry {
    /// How `other` looks like the mirror image of this shape, or `None` if it does not.
    #[must_use]
    pub fn mirror_image_in(&self, other: &Self) -> Option<MirrorImage> {
        if self.endpoints().len() != other.endpoints().len() {
            return None;
        }
        let mirror = Placement::IDENTITY.mirrored();
        let wanted: Vec<_> = self
            .endpoints()
            .iter()
            .map(|end| mirror.pose(*end))
            .collect();
        let first = *wanted.first()?;
        other.endpoints().iter().find_map(|lead| {
            let placement = Placement::aligning(*lead, first);
            let known = other.endpoints().iter().map(|end| placement.pose(*end));
            let mut known: Vec<_> = known.map(Some).collect();
            let mut ends = Vec::with_capacity(wanted.len());
            for end in &wanted {
                let mut free = known.iter_mut().enumerate();
                let (index, known) =
                    free.find(|(_, known)| known.is_some_and(|known| meets(known, *end)))?;
                *known = None;
                ends.push(EndpointIndex(index));
            }
            let image = MirrorImage { placement, ends };
            has_same_ways(self, other, &image).then_some(image)
        })
    }
}

impl Catalogue {
    /// The article of the same brand that looks like the mirror image of `article`, as the left
    /// turnout does to the right one.
    #[must_use]
    pub fn mirrored(&self, article: &Article) -> Option<&Arc<Article>> {
        let brand = &article.number()?.brand;
        self.articles().find(|other| {
            other.track.scale == article.track.scale
                && other.track.gauge == article.track.gauge
                && other.number().is_some_and(|number| number.brand == *brand)
                && article
                    .track
                    .geometry
                    .mirror_image_in(&other.track.geometry)
                    .is_some()
        })
    }
}

fn meets(one: Pose, other: Pose) -> bool {
    let kink = (one.direction - other.direction).normalised();
    one.position.distance(other.position) <= GAP.millimetres() && kink.abs() <= KINK
}

/// The ends of a way in either direction, and its length in millimetres.
type Way = ([Option<EndpointIndex>; 2], f64);

/// Whether both shapes lead between the same endpoints over the same lengths.
fn has_same_ways(shape: &TrackGeometry, other: &TrackGeometry, image: &MirrorImage) -> bool {
    let ways = sorted_ways(shape, |end| image.end(end));
    let others = sorted_ways(other, Some);
    has_all(&ways, &others) && has_all(&others, &ways)
}

/// The ways of a shape in an order in which [`has_all`] finds them, with `named` for its endpoints.
fn sorted_ways(
    shape: &TrackGeometry,
    named: impl Fn(EndpointIndex) -> Option<EndpointIndex>,
) -> Vec<Way> {
    let way = |way: &Route| {
        let mut ends = [way.from(), way.to()].map(|end| end.and_then(&named));
        ends.sort_unstable();
        (ends, way.length().millimetres())
    };
    let mut ways: Vec<_> = shape.routes().map(way).collect();
    ways.sort_unstable_by(in_order);
    ways
}

fn in_order((ends, length): &Way, (others, other): &Way) -> Ordering {
    ends.cmp(others).then(length.total_cmp(other))
}

/// Whether each of `wanted` has the ends of one of `ways` and about its length.
fn has_all(ways: &[Way], wanted: &[Way]) -> bool {
    let gap = GAP.millimetres();
    wanted.iter().all(|(ends, length)| {
        let shortest = (*ends, length - gap);
        let first = ways.partition_point(|way| in_order(way, &shortest).is_lt());
        let nearest = ways.get(first);
        nearest.is_some_and(|(others, other)| ends == others && *other <= length + gap)
    })
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Side;

    use super::*;
    use crate::measures::Measures;
    use crate::value::Value;

    fn mm(value: f64) -> Value<Length> {
        Value::plain(Length::from_millimetres(value))
    }

    fn turnout(side: Side, length: f64) -> TrackGeometry {
        let measures = Measures::Turnout {
            length: mm(length),
            lead: mm(20.0),
            radius: mm(600.0),
            angle: Value::plain(Angle::from_degrees(15.0)),
            side,
        };
        measures.geometry().unwrap()
    }

    #[test]
    fn a_right_turnout_is_the_mirror_image_of_the_left_one() {
        let (left, right) = (turnout(Side::Left, 200.0), turnout(Side::Right, 200.0));
        let image = left.mirror_image_in(&right).unwrap();
        for (index, end) in left.endpoints().iter().enumerate() {
            let twin = image.end(EndpointIndex(index)).unwrap();
            let twin = image.placement.pose(right.endpoint(twin).unwrap());
            assert!(meets(twin, Placement::IDENTITY.mirrored().pose(*end)));
        }
        assert_eq!(left.mirror_image_in(&left), None);
        assert_eq!(left.mirror_image_in(&turnout(Side::Right, 210.0)), None);
    }

    #[test]
    fn a_curve_is_its_own_mirror_image_the_other_way_round() {
        let measures = Measures::Curve {
            radius: mm(400.0),
            angle: Value::plain(Angle::from_degrees(30.0)),
        };
        let curve = measures.geometry().unwrap();
        let image = curve.mirror_image_in(&curve).unwrap();
        assert_eq!(image.end(EndpointIndex(0)), Some(EndpointIndex(1)));
        assert_eq!(image.end(EndpointIndex(1)), Some(EndpointIndex(0)));
    }
}
