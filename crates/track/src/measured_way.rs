// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Measuring along the track from one place to another (R-TRK-20).

use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Route;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::EndpointRef;
use crate::piece::Piece;
use crate::plan::TrackPlan;

/// How far a place may lie beside the curve that it belongs to, in millimetres.
pub(crate) const BESIDE: f64 = 0.01;

/// A place on the track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackPoint {
    /// The piece.
    pub piece: ObjectId,
    /// The place on one of its curves.
    pub position: DVec2,
}

/// The way along the track between two places.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasuredWay {
    /// The curves that it follows, in no order.
    pub curves: Vec<Curve>,
    /// The length along them.
    pub length: Length,
}

/// Where a way begins or ends within a piece.
#[derive(Clone, Copy)]
enum Mark {
    End(EndpointIndex),
    Place(DVec2),
}

impl TrackPlan {
    /// The place on the track of `piece` that lies nearest to `point`.
    #[must_use]
    pub fn point_on(&self, piece: ObjectId, point: DVec2) -> Option<TrackPoint> {
        let curves = self.piece(piece)?.curves();
        let nearest = curves.iter().map(|curve| curve.nearest(point));
        let nearest = nearest.min_by(|one, other| one.distance.total_cmp(&other.distance))?;
        Some(TrackPoint {
            piece,
            position: nearest.pose.position,
        })
    }

    /// The shortest way between two places that a train can take without turning back, or `None`
    /// if there is none.
    #[must_use]
    pub fn measured_way(&self, from: TrackPoint, to: TrackPoint) -> Option<MeasuredWay> {
        let (first, last) = (self.piece(from.piece)?, self.piece(to.piece)?);
        let (start, goal) = (Mark::Place(from.position), Mark::Place(to.position));
        let within = (from.piece == to.piece)
            .then(|| within(first, start, goal))
            .flatten();
        let outwards = self.connections_of(from.piece).filter_map(|(own, entry)| {
            let way = within_length(first, start, Mark::End(own.index))?;
            Some((entry, way))
        });
        let around = self.shortest(outwards, |entry| {
            let is_last = entry.piece == to.piece;
            is_last
                .then(|| within_length(last, Mark::End(entry.index), goal))
                .flatten()
        });
        let shorter = around.filter(|around| {
            let within = within.as_ref();
            within.is_none_or(|within| around.length < within.length)
        });
        let Some(around) = shorter else {
            return within;
        };
        self.traced(first, [start, goal], &around.entries, around.length)
    }

    /// The curves of the way from the first of `marks` in `first` through `entries` to the other.
    fn traced(
        &self,
        first: &Piece,
        [start, goal]: [Mark; 2],
        entries: &[EndpointRef],
        length: Length,
    ) -> Option<MeasuredWay> {
        let mut curves = Vec::new();
        let (mut piece, mut mark) = (first, start);
        for entry in entries {
            let exit = self.connected(*entry)?;
            curves.extend(within(piece, mark, Mark::End(exit.index))?.curves);
            piece = self.piece(entry.piece)?;
            mark = Mark::End(entry.index);
        }
        curves.extend(within(piece, mark, goal)?.curves);
        Some(MeasuredWay { curves, length })
    }
}

/// The shortest way within a piece.
fn within(piece: &Piece, from: Mark, to: Mark) -> Option<MeasuredWay> {
    let (route, [begin, end]) = shortest_route(piece, from, to)?;
    let mut curves = Vec::new();
    let mut passed = 0.0;
    for curve in route.curves() {
        let length = curve.length().millimetres();
        let [begin, end] = [begin, end].map(|mark| (mark - passed).clamp(0.0, length));
        passed += length;
        if begin < end {
            let [begin, end] = [begin, end].map(Length::from_millimetres);
            curves.push(curve.part(begin, end).ok()?.placed(piece.placement));
        }
    }
    let length = Length::from_millimetres(end - begin);
    Some(MeasuredWay { curves, length })
}

fn within_length(piece: &Piece, from: Mark, to: Mark) -> Option<Length> {
    let (_, [begin, end]) = shortest_route(piece, from, to)?;
    Some(Length::from_millimetres(end - begin))
}

/// The route through `piece` on which both marks lie closest together, with the two millimetres
/// along it at which they lie, the smaller one first.
fn shortest_route(piece: &Piece, from: Mark, to: Mark) -> Option<(&Route, [f64; 2])> {
    let routes = piece.geometry.as_deref()?.routes();
    let ways = routes.filter_map(|route| {
        let [from, to] = [from, to].map(|mark| along(route, piece.placement, mark));
        let (from, to) = (from?, to?);
        Some((route, [from.min(to), from.max(to)]))
    });
    ways.min_by(|(_, [one, end]), (_, [other, stop])| (end - one).total_cmp(&(stop - other)))
}

/// How many millimetres along `route` a mark lies, or `None` if it does not lie on it.
fn along(route: &Route, placement: Placement, mark: Mark) -> Option<f64> {
    let point = match mark {
        Mark::End(index) if route.from() == Some(index) => return Some(0.0),
        Mark::End(index) if route.to() == Some(index) => {
            return Some(route.length().millimetres());
        }
        Mark::End(_) => return None,
        Mark::Place(point) => point,
    };
    let mut passed = 0.0;
    for curve in route.curves() {
        let nearest = curve.placed(placement).nearest(point);
        if nearest.distance.millimetres() <= BESIDE {
            return Some(passed + nearest.along.millimetres());
        }
        passed += curve.length().millimetres();
    }
    None
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use spwk_geometry::api::Pose;
    use spwk_geometry::api::Side;
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::placing::NewPiece;
    use crate::test_track::fork;
    use crate::test_track::id;
    use crate::test_track::line_of;
    use crate::test_track::oval;
    use crate::test_track::with;

    fn measure(plan: &TrackPlan, from: (u64, [f64; 2]), to: (u64, [f64; 2])) -> Option<f64> {
        let [from, to] =
            [from, to].map(|(piece, at)| plan.point_on(id(piece), DVec2::from_array(at)));
        let way = plan.measured_way(from.unwrap(), to.unwrap())?;
        let drawn: f64 = way
            .curves
            .iter()
            .map(|curve| curve.length().millimetres())
            .sum();
        assert!((drawn - way.length.millimetres()).abs() < 1e-6, "{way:?}");
        Some(way.length.millimetres())
    }

    fn assert_measures(measured: Option<f64>, expected: f64) {
        let measured = measured.unwrap();
        assert!((measured - expected).abs() < 1e-6, "{measured} {expected}");
    }

    proptest! {
        #[test]
        fn on_a_line_the_way_is_as_long_as_the_distance(
            from in 1.0..499.0_f64, to in 1.0..499.0_f64,
        ) {
            let plan = line_of(5);
            let piece = |x: f64| (1_u32..=5).find(|piece| x <= f64::from(*piece) * 100.0).unwrap();
            let [one, other] = [from, to].map(|x| (u64::from(piece(x)), [x, 3.0]));
            assert_measures(measure(&plan, one, other), (from - to).abs());
        }
    }

    #[test]
    fn through_a_turnout_the_way_takes_the_track_of_its_ends() {
        let plan = fork();
        let end = plan.pieces().last().unwrap().curves()[0].end().position;
        let diverging = 600.0_f64.mul_add(15.0_f64.to_radians(), 20.0);
        let measured = measure(&plan, (1, [-30.0, 0.0]), (4, end.to_array()));
        assert_measures(measured, 30.0 + diverging + 100.0);
        assert_measures(measure(&plan, (1, [-30.0, 0.0]), (2, [150.0, 0.0])), 180.0);
        // From one track behind the points to the other a train would have to turn back.
        assert_eq!(measure(&plan, (3, [250.0, 0.0]), (4, end.to_array())), None);
        let beside = plan.piece(id(2)).unwrap().curves();
        let beside = beside.last().unwrap().end().position;
        assert_eq!(
            measure(&plan, (2, [190.0, 0.0]), (2, beside.to_array())),
            None
        );
    }

    #[test]
    fn around_a_loop_the_shorter_side_counts() {
        let plan = oval(&[1_000.0]);
        assert_measures(measure(&plan, (1, [10.0, 0.0]), (1, [900.0, 0.0])), 890.0);
        let half = 400.0 * std::f64::consts::PI;
        let around = measure(&plan, (1, [10.0, 0.0]), (3, [30.0, 800.0]));
        assert_measures(around, 10.0 + half + 30.0);
        let around = measure(&plan, (1, [990.0, 0.0]), (3, [970.0, 800.0]));
        assert_measures(around, 10.0 + half + 30.0);
    }

    #[test]
    fn a_way_out_and_back_into_the_same_piece_can_be_the_shorter_one() {
        let turn = |from, degrees| {
            let angle = Angle::from_degrees(degrees);
            Curve::arc(from, Length::from_millimetres(400.0), Side::Left, angle).unwrap()
        };
        let long = turn(Pose::new(DVec2::ZERO, Angle::ZERO), 350.0);
        let short = turn(long.end(), 10.0);
        let layer = TrackPlan::default().layers()[0].id;
        let pieces = [long, short].map(|curve| NewPiece::free(curve, layer));
        let plan = with(&TrackPlan::default(), pieces);
        assert_eq!(plan.open_endpoints().count(), 0);
        let degree = 400.0_f64 * 1.0_f64.to_radians();
        let at = |degrees: f64| {
            let place = long.pose_at(Length::from_millimetres(degrees * degree));
            (1, place.position.to_array())
        };
        assert_measures(measure(&plan, at(5.0), at(345.0)), 20.0 * degree);
        assert_measures(measure(&plan, at(5.0), at(45.0)), 40.0 * degree);
    }

    #[test]
    fn track_apart_has_no_way() {
        let plan = line_of(1);
        let layer = plan.layers()[0].id;
        let away = [DVec2::new(0.0, 50.0), DVec2::new(100.0, 50.0)];
        let away = Curve::between(away[0], away[1]).unwrap();
        let plan = with(&plan, [NewPiece::free(away, layer)]);
        assert_eq!(measure(&plan, (1, [5.0, 0.0]), (2, [5.0, 50.0])), None);
        assert_eq!(plan.point_on(id(77), DVec2::ZERO), None);
    }
}
