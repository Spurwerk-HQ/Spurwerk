// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ways through a piece of which only the ends are known.

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

/// The length of a piece with a single end, in millimetres.
const STUB: f64 = 10.0;
/// The angle below which two directions are the same, in radians.
const SAME_DIRECTION: f64 = 1e-4;
/// The handles of a Bézier that is nearly an arc reach over this share of the way.
const HANDLE: f64 = 1.0 / 3.0;

/// The most pairs of ends that are compared for all pieces of a layout.
const MOST_PAIRS: usize = 10_000_000;

/// Whether looking for the ways of pieces with these shapes takes no longer than it may.
pub(crate) fn are_few<'a>(shapes: impl Iterator<Item = &'a ImportedShape>) -> bool {
    let pairs = shapes.map(|shape| match shape {
        ImportedShape::Ways(_) => 0,
        ImportedShape::Ends(ends) | ImportedShape::SomeEnds { known: ends, .. } => {
            ends.len().saturating_mul(ends.len())
        }
    });
    pairs.fold(0, usize::saturating_add) <= MOST_PAIRS
}

/// The shape with the smoothest ways between `ends`, which look away from the piece; `None` if no
/// way can join them or there are more than [`ImportedPiece::MOST_ENDS`].
pub(crate) fn geometry(ends: &[Pose]) -> Option<TrackGeometry> {
    if ends.len() > ImportedPiece::MOST_ENDS {
        return None;
    }
    if let [end] = ends {
        let way = Curve::straight(end.reversed(), Length::from_millimetres(STUB)).ok()?;
        return TrackGeometry::new(ends.to_vec(), [(String::new(), vec![vec![way]])]).ok();
    }
    let numbered = || ends.iter().enumerate();
    let pairs: BTreeSet<_> = numbered()
        .filter_map(|(from, start)| {
            let others = numbered().filter(|(to, _)| *to != from);
            let partner = others.min_by(|(_, one), (_, other)| {
                detour(*start, **one).total_cmp(&detour(*start, **other))
            });
            partner.map(|(to, _)| (from.min(to), from.max(to)))
        })
        .collect();
    // Each way is a position of its own, since the ends do not tell which of them are open at once.
    let positions = pairs.into_iter().filter_map(|(from, to)| {
        let way = way(*ends.get(from)?, *ends.get(to)?)?;
        Some((String::new(), vec![vec![way]]))
    });
    TrackGeometry::new(ends.to_vec(), positions).ok()
}

/// How far the straight line between two ends turns away from the directions there.
fn offsets(from: Pose, to: Pose) -> [Angle; 2] {
    let line = Angle::from_radians((to.position - from.position).to_angle());
    let into = from.reversed().direction;
    [
        (line - into).normalised(),
        (to.direction - line).normalised(),
    ]
}

/// The greater, the less a train could go from one end to the other.
fn detour(from: Pose, to: Pose) -> f64 {
    let [start, end] = offsets(from, to);
    start.abs().radians() + end.abs().radians()
}

/// A straight, an arc or a smooth curve from one end to the other.
fn way(from: Pose, to: Pose) -> Option<Curve> {
    let [start, end] = offsets(from, to).map(Angle::radians);
    let distance = from.position.distance(to.position);
    let is_arc = (start - end).abs() <= SAME_DIRECTION;
    if is_arc && start.abs() <= SAME_DIRECTION {
        return Curve::between(from.position, to.position).ok();
    }
    if is_arc && start.abs() < Angle::QUARTER_TURN.radians() {
        let side = if start > 0.0 { Side::Left } else { Side::Right };
        let radius = Length::from_millimetres(distance / 2.0 / start.abs().sin());
        let angle = Angle::from_radians(2.0 * start.abs());
        return Curve::arc(from.reversed(), radius, side, angle).ok();
    }
    let handle = |pose: Pose| pose.reversed().tangent() * (distance * HANDLE);
    let points: [DVec2; 4] = [
        from.position,
        from.position + handle(from),
        to.position + handle(to),
        to.position,
    ];
    Curve::bezier(Bezier(points)).ok()
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::EndpointIndex;
    use spwk_geometry::api::Shape;

    use super::*;

    fn end(x: f64, y: f64, direction: f64) -> Pose {
        Pose::new(DVec2::new(x, y), Angle::from_degrees(direction))
    }

    /// The ends that each way joins.
    fn joined(ends: &[Pose]) -> Vec<[usize; 2]> {
        let geometry = geometry(ends).unwrap();
        let ways = geometry.routes();
        ways.map(|way| [way.from(), way.to()].map(|end| end.map(|EndpointIndex(end)| end).unwrap()))
            .collect()
    }

    #[test]
    fn two_ends_are_joined_by_the_simplest_curve() {
        for (to, is_expected) in [
            (
                end(100.0, 0.0, 0.0),
                (|shape| matches!(shape, Shape::Straight)) as fn(_) -> _,
            ),
            (end(100.0, 100.0, 90.0), |shape| {
                matches!(shape, Shape::Arc { radius, side: Side::Left, .. }
                    if (radius.millimetres() - 100.0).abs() < 1e-9)
            }),
            (end(100.0, -20.0, 0.0), |shape| {
                matches!(shape, Shape::Bezier(_))
            }),
        ] {
            let ends = [end(0.0, 0.0, 180.0), to];
            let geometry = geometry(&ends).unwrap();
            let way = geometry.routes().next().unwrap();
            assert!(is_expected(way.curves()[0].shape()), "{way:?}");
            assert_eq!(way.from(), Some(EndpointIndex(0)));
            assert_eq!(way.to(), Some(EndpointIndex(1)));
            let kink = (way.curves()[0].end().direction - to.direction).normalised();
            assert!(kink.abs().degrees() < 1e-6);
        }
    }

    #[test]
    fn the_branches_of_a_turnout_lead_to_its_beginning() {
        let turnout = [
            end(0.0, 0.0, 180.0),
            end(200.0, 0.0, 0.0),
            end(190.0, 25.0, 15.0),
        ];
        assert_eq!(joined(&turnout), [[0, 1], [0, 2]]);
    }

    #[test]
    fn the_tracks_of_a_crossing_do_not_meet() {
        let crossing = [
            end(0.0, 0.0, 180.0),
            end(200.0, 0.0, 0.0),
            end(5.0, -25.0, 195.0),
            end(195.0, 25.0, 15.0),
        ];
        assert_eq!(joined(&crossing), [[0, 1], [2, 3]]);
    }

    #[test]
    fn a_single_end_gets_a_short_track() {
        let geometry = geometry(&[end(50.0, 0.0, 0.0)]).unwrap();
        let way = geometry.routes().next().unwrap();
        assert_eq!((way.from(), way.to()), (Some(EndpointIndex(0)), None));
    }

    #[test]
    fn more_ends_than_a_piece_can_have_get_no_ways() {
        let ends = |count: u16| -> Vec<_> {
            let end = |number| end(f64::from(number), 0.0, 90.0);
            (0..count).map(end).collect()
        };
        assert!(geometry(&ends(360)).is_some());
        assert_eq!(geometry(&ends(361)), None);
    }

    #[test]
    fn the_pieces_of_a_layout_have_a_limit_of_pairs_of_ends() {
        let mut shapes = vec![ImportedShape::Ends(vec![Pose::default(); 100]); 1_000];
        assert!(are_few(shapes.iter()));
        let known = TrackGeometry::of_curve(Curve::between(DVec2::ZERO, DVec2::X).unwrap());
        shapes.push(ImportedShape::Ways(known));
        assert!(are_few(shapes.iter()));
        shapes.push(ImportedShape::SomeEnds {
            known: vec![Pose::default()],
            missing: 1,
        });
        assert!(!are_few(shapes.iter()));
    }

    #[test]
    fn ends_at_one_place_have_no_way_between_them() {
        assert_eq!(geometry(&[]), None);
        assert_eq!(geometry(&[end(0.0, 0.0, 0.0), end(0.0, 0.0, 180.0)]), None);
    }
}
