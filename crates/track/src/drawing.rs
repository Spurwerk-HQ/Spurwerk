// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Drawing track between points and open endpoints.

use std::f64::consts::FRAC_PI_2;

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::connecting::Tolerance;
use crate::piece::EndpointRef;
use crate::plan::TrackPlan;

/// The share of the gap at which a Bézier with equal handles comes closest to an arc.
const HANDLE: f64 = 0.4;

/// Track that a drag draws, not yet part of the plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawnTrack {
    /// The way of the track.
    pub curve: Curve,
    /// The open endpoint that its start joins.
    pub start: Option<EndpointRef>,
    /// The open endpoint that its end joins.
    pub end: Option<EndpointRef>,
}

impl TrackPlan {
    /// The track that a drag from one point to another draws, or `None` if no curve leads there.
    ///
    /// An open endpoint within `reach` of a point takes its place, and the track leaves it without a
    /// kink: as a straight while the other point lies within `reach` of its direction, otherwise as
    /// an arc. Between two endpoints it is an arc where one fits and a Bézier elsewhere.
    #[must_use]
    pub fn draw(&self, from: DVec2, to: DVec2, reach: Length) -> Option<DrawnTrack> {
        let start = self.open_end_near(from, reach);
        let end = self
            .open_end_near(to, reach)
            .filter(|end| Some(*end) != start);
        let curve = match (start, end) {
            (Some((_, start)), Some((_, end))) => curve_between(start, end).ok()?,
            (Some((_, start)), None) => curve_towards(start, to, reach)?,
            (None, Some((_, end))) => curve_towards(end, from, reach)?.reversed(),
            (None, None) => Curve::between(from, to).ok()?,
        };
        Some(DrawnTrack {
            curve,
            start: start.map(|(end, _)| end),
            end: end.map(|(end, _)| end),
        })
    }

    /// The open endpoint of an unlocked piece that lies nearest to `point` within `reach`.
    #[must_use]
    pub fn open_end_near(&self, point: DVec2, reach: Length) -> Option<(EndpointRef, Pose)> {
        self.open_endpoints()
            .map(|(end, pose)| (pose.position.distance(point), end, pose))
            .filter(|(distance, end, _)| {
                *distance <= reach.millimetres() && self.is_editable(end.piece)
            })
            .min_by(|(left, ..), (right, ..)| left.total_cmp(right))
            .map(|(_, end, pose)| (end, pose))
    }

    /// The open endpoints of a piece.
    pub fn open_ends_of(&self, piece: ObjectId) -> impl Iterator<Item = (EndpointRef, Pose)> {
        let endpoints = self
            .piece(piece)
            .into_iter()
            .flat_map(|piece| piece.endpoints());
        endpoints
            .map(move |(index, pose)| (EndpointRef { piece, index }, pose))
            .filter(|(end, _)| !self.is_connected(*end))
    }

    /// The open endpoints of two pieces that lie nearest to each other.
    #[must_use]
    pub fn nearest_open_ends(&self, one: ObjectId, other: ObjectId) -> Option<[EndpointRef; 2]> {
        self.open_ends_of(one)
            .flat_map(|(own, from)| {
                self.open_ends_of(other).map(move |(end, to)| {
                    let distance = from.position.distance_squared(to.position);
                    (distance, [own, end])
                })
            })
            .min_by(|(left, _), (right, _)| left.total_cmp(right))
            .map(|(_, ends)| ends)
    }
}

/// The curve without kinks between two endpoints that look away from their pieces.
pub(crate) fn curve_between(one: Pose, other: Pose) -> Result<Curve, GeometryError> {
    let tolerance = Tolerance::default();
    let arc = curve_towards(one, other.position, tolerance.gap);
    if let Some(arc) = arc.filter(|arc| tolerance.joins(arc.end(), other)) {
        return Ok(arc);
    }
    let handle = one.position.distance(other.position) * HANDLE;
    Curve::bezier(Bezier([
        one.position,
        one.position + one.tangent() * handle,
        other.position + other.tangent() * handle,
        other.position,
    ]))
}

/// The straight or the arc of up to half a circle that leaves `start` towards `point`.
fn curve_towards(start: Pose, point: DVec2, reach: Length) -> Option<Curve> {
    let way = point - start.position;
    let (ahead, aside) = (way.dot(start.tangent()), way.dot(start.left()));
    if ahead > 0.0 && aside.abs() <= reach.millimetres() {
        return Curve::straight(start, Length::from_millimetres(ahead)).ok();
    }
    let chord_angle = aside.atan2(ahead);
    if chord_angle.abs() > FRAC_PI_2 {
        return None;
    }
    let side = if aside > 0.0 { Side::Left } else { Side::Right };
    let radius = way.length() / (2.0 * chord_angle.abs().sin());
    let turn = Angle::from_radians(2.0 * chord_angle.abs());
    Curve::arc(start, Length::from_millimetres(radius), side, turn).ok()
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Shape;

    use super::*;
    use crate::placing::NewPiece;
    use crate::test_track::id;
    use crate::test_track::line_of;

    const REACH: Length = Length::from_millimetres(5.0);

    fn at(x: f64, y: f64) -> DVec2 {
        DVec2::new(x, y)
    }

    /// `plan` with a straight between two points more.
    fn with_straight(plan: &TrackPlan, from: DVec2, to: DVec2) -> TrackPlan {
        let layer = plan.layers()[0].id;
        let piece = NewPiece::free(Curve::between(from, to).unwrap(), layer);
        let new_id = plan.last_id().next().unwrap();
        let edit = plan.place([piece], new_id, Tolerance::default()).unwrap();
        let mut plan = plan.clone();
        plan.apply(&edit);
        plan
    }

    #[test]
    fn far_from_other_track_a_drag_draws_a_straight() {
        let drawn = line_of(1)
            .draw(at(0.0, 50.0), at(30.0, 90.0), REACH)
            .unwrap();
        assert_eq!((drawn.start, drawn.end), (None, None));
        assert_eq!(drawn.curve.shape(), Shape::Straight);
        assert!((drawn.curve.length().millimetres() - 50.0).abs() < 1e-9);
    }

    #[test]
    fn from_an_open_end_track_goes_on_without_a_kink() {
        let plan = line_of(2);
        let drawn = plan.draw(at(203.0, 1.0), at(300.0, 4.0), REACH).unwrap();
        assert_eq!(drawn.start.unwrap().piece, id(2));
        assert_eq!(drawn.curve.shape(), Shape::Straight);
        assert!((drawn.curve.length().millimetres() - 100.0).abs() < 1e-9);

        let drawn = plan.draw(at(200.0, 0.0), at(300.0, -100.0), REACH).unwrap();
        let Shape::Arc {
            radius,
            side,
            angle,
        } = drawn.curve.shape()
        else {
            panic!("{drawn:?}");
        };
        assert_eq!(side, Side::Right);
        assert!((radius.millimetres() - 100.0).abs() < 1e-9);
        assert!((angle.degrees() - 90.0).abs() < 1e-9);
        assert!(drawn.curve.end().position.distance(at(300.0, -100.0)) < 1e-9);
    }

    #[test]
    fn towards_an_open_end_track_arrives_without_a_kink() {
        let drawn = line_of(1)
            .draw(at(200.0, 100.0), at(102.0, 0.0), REACH)
            .unwrap();
        assert_eq!(drawn.start, None);
        assert_eq!(drawn.end.unwrap().piece, id(1));
        let end = drawn.curve.end();
        assert!(end.position.distance(at(100.0, 0.0)) < 1e-9);
        assert!(end.tangent().distance(at(-1.0, 0.0)) < 1e-9);
    }

    #[test]
    fn two_open_ends_get_an_arc_or_a_smooth_curve() {
        let plan = with_straight(&line_of(1), at(200.0, 100.0), at(200.0, 200.0));
        let drawn = plan.draw(at(100.0, 0.0), at(200.0, 100.0), REACH).unwrap();
        assert!(matches!(drawn.curve.shape(), Shape::Arc { .. }));

        let plan = with_straight(&line_of(1), at(200.0, 50.0), at(300.0, 50.0));
        let drawn = plan.draw(at(100.0, 0.0), at(200.0, 50.0), REACH).unwrap();
        assert!(matches!(drawn.curve.shape(), Shape::Bezier(_)));
        assert!(drawn.curve.start().tangent().distance(DVec2::X) < 1e-9);
        assert!(drawn.curve.end().tangent().distance(DVec2::X) < 1e-9);
        let ends = plan.nearest_open_ends(id(1), id(2)).unwrap();
        assert_eq!(Some(ends), drawn.start.zip(drawn.end).map(Into::into));
    }

    #[test]
    fn no_track_turns_back_or_has_no_length() {
        let plan = line_of(1);
        assert_eq!(plan.draw(at(100.0, 0.0), at(50.0, 40.0), REACH), None);
        assert_eq!(
            plan.draw(at(100.0, 0.0), at(101.0, 0.0), Length::ZERO)
                .unwrap()
                .end,
            None
        );
        assert_eq!(plan.draw(at(100.0, 0.0), at(100.0, 0.0), REACH), None);
    }

    #[test]
    fn locked_track_takes_part_in_nothing() {
        let plan = line_of(1);
        let edit = plan.set_locked(&[id(1)].into(), true).unwrap();
        let mut locked = plan;
        locked.apply(&edit);
        assert_eq!(locked.open_end_near(at(100.0, 0.0), REACH), None);
    }
}
