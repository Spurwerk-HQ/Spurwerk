// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The shape of a track article.

use std::collections::HashSet;

use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::CurveKey;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::is_distance;
use spwk_geometry::api::is_place;
use spwk_shared_kernel::api::Length;

/// The number of an endpoint within its article, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EndpointIndex(pub usize);

/// A way through a track piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    curves: Vec<Curve>,
    from: Option<EndpointIndex>,
    to: Option<EndpointIndex>,
}

impl Route {
    /// The curves along the way.
    #[must_use]
    pub fn curves(&self) -> &[Curve] {
        &self.curves
    }

    /// The endpoint at which the way begins, or `None` if the track ends there.
    #[must_use]
    pub const fn from(&self) -> Option<EndpointIndex> {
        self.from
    }

    /// The endpoint at which the way ends, or `None` if the track ends there.
    #[must_use]
    pub const fn to(&self) -> Option<EndpointIndex> {
        self.to
    }

    /// The length along the curves.
    #[must_use]
    pub fn length(&self) -> Length {
        self.curves.iter().map(Curve::length).sum()
    }
}

/// A position of the moving parts, with the ways that are open in it. Track without moving parts
/// has one.
#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    /// The name of the position in the data, such as `Normal`.
    pub name: String,
    /// The ways that are open.
    pub routes: Vec<Route>,
}

/// Why a shape cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TrackGeometryError {
    /// No way leads through the article.
    #[error("no way leads through the article")]
    NoRoute,
    /// The curves of a way do not join.
    #[error("the curves of a way do not join")]
    Gap,
    /// An endpoint lies too far away, or a way is too long.
    #[error("an endpoint lies too far away, or a way is too long")]
    OutOfReach,
    /// There are too many endpoints, positions, ways or curves.
    #[error("there are too many endpoints, positions, ways or curves")]
    TooManyParts,
}

/// The endpoints of a track article and the ways between them, in millimetres about its origin.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackGeometry {
    endpoints: Vec<Pose>,
    positions: Vec<Position>,
}

impl TrackGeometry {
    /// How far the ends of two curves of a route may lie apart. Data of other programs is rounded
    /// to about this.
    pub const LARGEST_GAP: Length = Length::from_millimetres(0.1);

    /// The most endpoints of a shape, more than those of a turntable with 360 places.
    pub const MOST_ENDPOINTS: usize = 1_000;
    /// The most positions of the moving parts.
    pub const MOST_POSITIONS: usize = 1_000;
    /// The most ways in all positions together.
    pub const MOST_ROUTES: usize = 1_000;
    /// The most curves of all ways together.
    pub const MOST_CURVES: usize = 10_000;

    /// Whether a shape can have ways of so many curves each, in all positions together.
    pub fn takes_ways(curves: impl IntoIterator<Item = usize>) -> bool {
        let count = |(ways, all), curves| (ways + 1, all + curves);
        let (ways, all) = curves.into_iter().fold((0, 0), count);
        ways <= Self::MOST_ROUTES && all <= Self::MOST_CURVES
    }

    /// Builds a shape from its endpoints, which look away from the track, and from the curves of
    /// each way in each named position.
    ///
    /// # Errors
    ///
    /// The error says why the shape cannot be used.
    pub fn new(
        endpoints: Vec<Pose>,
        positions: impl IntoIterator<Item = (String, Vec<Vec<Curve>>)>,
    ) -> Result<Self, TrackGeometryError> {
        let positions: Vec<_> = positions.into_iter().collect();
        let ways = positions.iter().flat_map(|(_, ways)| ways);
        if endpoints.len() > Self::MOST_ENDPOINTS
            || positions.len() > Self::MOST_POSITIONS
            || !Self::takes_ways(ways.map(Vec::len))
        {
            return Err(TrackGeometryError::TooManyParts);
        }
        let positions = positions
            .into_iter()
            .map(|(name, ways)| {
                let routes = ways
                    .into_iter()
                    .map(|curves| route(curves, &endpoints))
                    .collect::<Result<_, _>>()?;
                Ok(Position { name, routes })
            })
            .collect::<Result<Vec<Position>, TrackGeometryError>>()?;
        if positions.iter().all(|position| position.routes.is_empty()) {
            return Err(TrackGeometryError::NoRoute);
        }
        let geometry = Self {
            endpoints,
            positions,
        };
        if geometry.is_within_reach() {
            Ok(geometry)
        } else {
            Err(TrackGeometryError::OutOfReach)
        }
    }

    /// The shape of one curve with an endpoint at either end.
    #[must_use]
    pub fn of_curve(curve: Curve) -> Self {
        Self {
            endpoints: vec![curve.start().reversed(), curve.end()],
            positions: vec![Position {
                name: String::new(),
                routes: vec![Route {
                    curves: vec![curve],
                    from: Some(EndpointIndex(0)),
                    to: Some(EndpointIndex(1)),
                }],
            }],
        }
    }

    /// The endpoints, looking away from the track.
    #[must_use]
    pub fn endpoints(&self) -> &[Pose] {
        &self.endpoints
    }

    /// The endpoint with this number.
    #[must_use]
    pub fn endpoint(&self, index: EndpointIndex) -> Option<Pose> {
        self.endpoints.get(index.0).copied()
    }

    /// The positions of the moving parts.
    #[must_use]
    pub fn positions(&self) -> &[Position] {
        &self.positions
    }

    /// The length of the longest way.
    #[must_use]
    pub fn length(&self) -> Length {
        let lengths = self.routes().map(Route::length);
        lengths.max_by(Length::total_cmp).unwrap_or(Length::ZERO)
    }

    /// Every way in every position.
    pub fn routes(&self) -> impl Iterator<Item = &Route> {
        self.positions.iter().flat_map(|position| &position.routes)
    }

    /// How many curves all ways have, one that several ways use counted for each of them.
    #[must_use]
    pub fn curve_count(&self) -> usize {
        self.routes().map(|way| way.curves().len()).sum()
    }

    /// Every curve, each once, although several ways may use it.
    #[must_use]
    pub fn curves(&self) -> Vec<Curve> {
        let mut seen = HashSet::new();
        let curves = self.routes().flat_map(Route::curves).copied();
        curves
            .filter(|curve| seen.insert(CurveKey::of(curve)))
            .collect()
    }

    /// The shape after a movement. It may lie beyond reach.
    #[must_use]
    pub fn placed(&self, placement: Placement) -> Self {
        let route = |route: &Route| Route {
            curves: route
                .curves
                .iter()
                .map(|curve| curve.placed(placement))
                .collect(),
            ..*route
        };
        Self {
            endpoints: self
                .endpoints
                .iter()
                .map(|endpoint| placement.pose(*endpoint))
                .collect(),
            positions: self
                .positions
                .iter()
                .map(|position| Position {
                    name: position.name.clone(),
                    routes: position.routes.iter().map(route).collect(),
                })
                .collect(),
        }
    }

    /// Whether every endpoint, curve and way lies within reach, also after the shape was placed.
    #[must_use]
    pub fn is_within_reach(&self) -> bool {
        let is_end = |end: &Pose| is_place(end.position) && end.direction.is_finite();
        let is_way = |way: &Route| {
            is_distance(way.length()) && way.curves.iter().all(Curve::is_within_reach)
        };
        self.endpoints.iter().all(is_end) && self.routes().all(is_way)
    }

    /// The rectangle around all curves.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        self.routes()
            .flat_map(Route::curves)
            .map(Curve::bounds)
            .reduce(Bounds::union)
    }
}

fn route(curves: Vec<Curve>, endpoints: &[Pose]) -> Result<Route, TrackGeometryError> {
    let (Some(first), Some(last)) = (curves.first(), curves.last()) else {
        return Err(TrackGeometryError::NoRoute);
    };
    let has_gap = curves.windows(2).any(|pair| {
        let [before, after] = pair else { return false };
        !is_near(before.end().position, after.start().position)
    });
    if has_gap {
        return Err(TrackGeometryError::Gap);
    }
    let from = endpoint_at(first.start().reversed(), endpoints);
    let to = endpoint_at(last.end(), endpoints);
    Ok(Route { curves, from, to })
}

/// The endpoint at `end`; of several at one place, as on a closed circle, the one that looks the
/// same way.
fn endpoint_at(end: Pose, endpoints: &[Pose]) -> Option<EndpointIndex> {
    let kink = |endpoint: &Pose| (endpoint.direction - end.direction).normalised().abs();
    endpoints
        .iter()
        .enumerate()
        .filter(|(_, endpoint)| is_near(endpoint.position, end.position))
        .min_by(|(_, left), (_, right)| kink(left).radians().total_cmp(&kink(right).radians()))
        .map(|(index, _)| EndpointIndex(index))
}
fn is_near(left: DVec2, right: DVec2) -> bool {
    left.distance(right) <= TrackGeometry::LARGEST_GAP.millimetres()
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::FARTHEST;
    use spwk_geometry::api::Side;
    use spwk_shared_kernel::api::Angle;

    use super::*;

    fn straight(from: f64, to: f64) -> Curve {
        Curve::between(DVec2::new(from, 0.0), DVec2::new(to, 0.0)).unwrap()
    }

    fn one_way(curves: Vec<Curve>) -> Vec<(String, Vec<Vec<Curve>>)> {
        vec![(String::new(), vec![curves])]
    }

    #[test]
    fn a_way_knows_the_endpoints_it_joins() {
        let whole = straight(0.0, 100.0);
        let endpoints = vec![whole.end(), whole.start().reversed()];
        let geometry = TrackGeometry::new(
            endpoints,
            one_way(vec![straight(0.0, 40.0), straight(40.05, 100.0)]),
        )
        .unwrap();
        let route = geometry.routes().next().unwrap();
        assert_eq!(route.from(), Some(EndpointIndex(1)));
        assert_eq!(route.to(), Some(EndpointIndex(0)));
        assert!((route.length().millimetres() - 99.95).abs() < 1e-9);
    }

    #[test]
    fn a_closed_circle_has_two_endpoints() {
        let radius = Length::from_millimetres(360.0);
        let circle = Curve::arc(Pose::default(), radius, Side::Left, Angle::FULL_TURN).unwrap();
        let built = TrackGeometry::of_curve(circle);
        let endpoints = built.endpoints().to_vec();
        assert_eq!(
            TrackGeometry::new(endpoints, one_way(vec![circle])),
            Ok(built)
        );
    }

    #[test]
    fn a_buffer_stop_has_an_open_way() {
        let curve = straight(0.0, 50.0);
        let geometry =
            TrackGeometry::new(vec![curve.start().reversed()], one_way(vec![curve])).unwrap();
        assert_eq!(geometry.routes().next().unwrap().to(), None);
    }

    #[test]
    fn refuses_a_way_with_a_gap_and_a_shape_without_a_way() {
        let curves = vec![straight(0.0, 40.0), straight(41.0, 100.0)];
        let gap = TrackGeometry::new(Vec::new(), one_way(curves));
        assert_eq!(gap, Err(TrackGeometryError::Gap));
        let empty = TrackGeometry::new(Vec::new(), Vec::new());
        assert_eq!(empty, Err(TrackGeometryError::NoRoute));
    }

    #[test]
    fn a_shape_has_so_many_parts() {
        type G = TrackGeometry;
        let curve = straight(0.0, 1.0);
        let build = |endpoints, positions, ways, curves| {
            let end = Pose::new(DVec2::ZERO, Angle::ZERO);
            let back_and_forth = [curve, curve.reversed()].into_iter().cycle();
            let mut first = vec![vec![curve]; ways];
            first[0] = back_and_forth.take(curves).collect();
            let mut all = vec![first];
            all.resize(positions, Vec::new());
            let named = all.into_iter().map(|ways| (String::new(), ways));
            G::new(vec![end; endpoints], named).err()
        };
        let most = [G::MOST_ENDPOINTS, G::MOST_POSITIONS, G::MOST_ROUTES];
        let [ends, positions, ways] = most;
        let curves = G::MOST_CURVES + 1 - ways;
        assert_eq!(build(ends, positions, ways, curves), None);
        for refused in [
            build(ends + 1, 1, 1, 1),
            build(0, positions + 1, 1, 1),
            build(0, 1, ways + 1, 1),
            build(0, 1, 2, G::MOST_CURVES),
        ] {
            assert_eq!(refused, Some(TrackGeometryError::TooManyParts));
        }
    }

    #[test]
    fn a_shape_stays_within_reach() {
        let far = FARTHEST.millimetres();
        let half = straight(0.0, far / 2.0);
        let end = |x: f64| vec![Pose::new(DVec2::new(x, 0.0), Angle::ZERO)];
        let near = TrackGeometry::new(end(far), one_way(vec![half])).unwrap();
        let moved = near.placed(Placement::new(DVec2::X, Angle::ZERO));
        assert!(near.is_within_reach() && !moved.is_within_reach());
        for x in [far + 1.0, 1e300, f64::NAN] {
            let beyond = TrackGeometry::new(end(x), one_way(vec![half]));
            assert_eq!(beyond, Err(TrackGeometryError::OutOfReach), "{x}");
        }
        let there_and_back = [half, half.reversed()];
        let long = there_and_back.iter().cycle().take(3).copied().collect();
        let long = TrackGeometry::new(Vec::new(), one_way(long));
        assert_eq!(long, Err(TrackGeometryError::OutOfReach));
    }

    #[test]
    fn a_placed_shape_keeps_its_ways() {
        let geometry = TrackGeometry::of_curve(straight(0.0, 100.0));
        let turned = geometry.placed(Placement::new(DVec2::X, Angle::QUARTER_TURN));
        let [start, end] = [0, 1].map(|index| turned.endpoint(EndpointIndex(index)).unwrap());
        assert!(start.position.distance(DVec2::X) < 1e-9);
        assert!(end.position.distance(DVec2::new(1.0, 100.0)) < 1e-9);
        let route = turned.routes().next().unwrap();
        assert_eq!(route.to(), Some(EndpointIndex(1)));
        assert!(route.curves()[0].end().position.distance(end.position) < 1e-9);
    }

    #[test]
    fn a_curve_shared_by_two_ways_counts_once() {
        let shared = straight(0.0, 40.0);
        let ways = vec![vec![shared, straight(40.0, 100.0)], vec![shared]];
        let geometry = TrackGeometry::new(Vec::new(), vec![("Normal".to_owned(), ways)]).unwrap();
        assert_eq!(geometry.curves().len(), 2);
    }
}
