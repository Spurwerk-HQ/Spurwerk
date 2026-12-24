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

/// The handles of a Bézier between two endpoints as shares of the gap: the first comes closest to an
/// arc, the others bend more gently where the endpoints look past each other.
const HANDLES: [f64; 7] = [0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];

/// What rounding may take from a radius.
const ROUNDING: Length = Length::from_millimetres(1e-6);

/// Track that a drag draws, not yet part of the plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawnTrack {
    /// The way of the track.
    pub curve: Curve,
    /// The endpoint that its start joins.
    pub start: Option<EndpointRef>,
    /// The endpoint that its end joins.
    pub end: Option<EndpointRef>,
}

/// Why a drag draws nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Undrawn {
    /// The points coincide, or the track would have to turn back.
    #[error("no curve leads there")]
    NoWay,
    /// Every curve between the two endpoints bends below the minimum radius.
    #[error("the track would be tighter than the minimum radius")]
    TooTight,
}

impl TrackPlan {
    /// The track that a drag from one point to another draws, nowhere tighter than `minimum`
    /// (R-TRK-5).
    ///
    /// An open endpoint within `reach` of a point takes its place, and the track leaves it without a
    /// kink: as a straight while the other point lies within `reach` of its direction, otherwise as
    /// an arc. An arc that would be too tight takes the minimum radius and ends as near to the point
    /// as it can. Between two endpoints the track is an arc where one fits and a Bézier elsewhere.
    ///
    /// # Errors
    ///
    /// The error says why there is no such track.
    pub fn draw(
        &self,
        from: DVec2,
        to: DVec2,
        reach: Length,
        minimum: Option<Length>,
    ) -> Result<DrawnTrack, Undrawn> {
        let start = self.open_end_near(from, reach);
        let end = self
            .open_end_near(to, reach)
            .filter(|end| Some(*end) != start);
        let curve = match (start, end) {
            (Some((_, start)), Some((_, end))) => {
                let curve = curve_between(start, end, minimum).or(Err(Undrawn::NoWay))?;
                if !keeps(&curve, minimum) {
                    return Err(Undrawn::TooTight);
                }
                curve
            }
            (Some((_, start)), None) => {
                curve_towards(start, to, reach, minimum).ok_or(Undrawn::NoWay)?
            }
            (None, Some((_, end))) => curve_towards(end, from, reach, minimum)
                .ok_or(Undrawn::NoWay)?
                .reversed(),
            (None, None) => Curve::between(from, to).or(Err(Undrawn::NoWay))?,
        };
        Ok(DrawnTrack {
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

/// The curve without kinks between two endpoints that look away from their pieces: the first that
/// keeps `minimum`, or else the gentlest.
pub(crate) fn curve_between(
    one: Pose,
    other: Pose,
    minimum: Option<Length>,
) -> Result<Curve, GeometryError> {
    let tolerance = Tolerance::default();
    let arc = curve_towards(one, other.position, tolerance.gap, minimum);
    if let Some(arc) = arc.filter(|arc| tolerance.joins(arc.end(), other)) {
        return Ok(arc);
    }
    let gap = one.position.distance(other.position);
    let bent = |share: f64| {
        let handle = gap * share;
        Curve::bezier(Bezier([
            one.position,
            one.position + one.tangent() * handle,
            other.position + other.tangent() * handle,
            other.position,
        ]))
    };
    let [usual, gentler @ ..] = HANDLES;
    let mut gentlest = bent(usual)?;
    for share in gentler {
        if keeps(&gentlest, minimum) {
            break;
        }
        let curve = bent(share)?;
        if tightness(&curve) < tightness(&gentlest) {
            gentlest = curve;
        }
    }
    Ok(gentlest)
}

/// Whether `curve` is nowhere tighter than `minimum`.
pub(crate) fn keeps(curve: &Curve, minimum: Option<Length>) -> bool {
    let radius = curve.tightest().radius();
    minimum.is_none_or(|minimum| radius.is_none_or(|radius| radius >= minimum - ROUNDING))
}

fn tightness(curve: &Curve) -> f64 {
    curve.tightest().radians_per_millimetre().abs()
}

/// The straight or the arc of up to half a circle that leaves `start` towards `point`, no tighter
/// than `minimum`.
pub(crate) fn curve_towards(
    start: Pose,
    point: DVec2,
    reach: Length,
    minimum: Option<Length>,
) -> Option<Curve> {
    let way = point - start.position;
    let (ahead, aside) = (way.dot(start.tangent()), way.dot(start.left()));
    if ahead > 0.0 && aside.abs() <= reach.millimetres() {
        return Curve::straight(start, Length::from_millimetres(ahead)).ok();
    }
    let chord_angle = aside.atan2(ahead).abs();
    if chord_angle > FRAC_PI_2 {
        return None;
    }
    let side = if aside > 0.0 { Side::Left } else { Side::Right };
    let radius = Length::from_millimetres(way.length() / (2.0 * chord_angle.sin()));
    let (radius, turn) = match minimum {
        Some(minimum) if radius < minimum => {
            // The place on the circle that lies in line with its centre and the point.
            let below_centre = minimum.millimetres() - aside.abs();
            (minimum, ahead.atan2(below_centre))
        }
        _ => (radius, 2.0 * chord_angle),
    };
    Curve::arc(start, radius, side, Angle::from_radians(turn)).ok()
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
            .draw(at(0.0, 50.0), at(30.0, 90.0), REACH, None)
            .unwrap();
        assert_eq!((drawn.start, drawn.end), (None, None));
        assert_eq!(drawn.curve.shape(), Shape::Straight);
        assert!((drawn.curve.length().millimetres() - 50.0).abs() < 1e-9);
    }

    #[test]
    fn from_an_open_end_track_goes_on_without_a_kink() {
        let plan = line_of(2);
        let drawn = plan
            .draw(at(203.0, 1.0), at(300.0, 4.0), REACH, None)
            .unwrap();
        assert_eq!(drawn.start.unwrap().piece, id(2));
        assert_eq!(drawn.curve.shape(), Shape::Straight);
        assert!((drawn.curve.length().millimetres() - 100.0).abs() < 1e-9);

        let drawn = plan
            .draw(at(200.0, 0.0), at(300.0, -100.0), REACH, None)
            .unwrap();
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
            .draw(at(200.0, 100.0), at(102.0, 0.0), REACH, None)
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
        let drawn = plan
            .draw(at(100.0, 0.0), at(200.0, 100.0), REACH, None)
            .unwrap();
        assert!(matches!(drawn.curve.shape(), Shape::Arc { .. }));

        let plan = with_straight(&line_of(1), at(200.0, 50.0), at(300.0, 50.0));
        let drawn = plan
            .draw(at(100.0, 0.0), at(200.0, 50.0), REACH, None)
            .unwrap();
        assert!(matches!(drawn.curve.shape(), Shape::Bezier(_)));
        assert!(drawn.curve.start().tangent().distance(DVec2::X) < 1e-9);
        assert!(drawn.curve.end().tangent().distance(DVec2::X) < 1e-9);
        let ends = plan.nearest_open_ends(id(1), id(2)).unwrap();
        assert_eq!(Some(ends), drawn.start.zip(drawn.end).map(Into::into));
    }

    #[test]
    fn drawn_track_keeps_the_minimum_radius() {
        let plan = line_of(1);
        let minimum = Some(Length::from_millimetres(150.0));
        let point = at(200.0, 100.0);
        let drawn = plan.draw(at(100.0, 0.0), point, REACH, minimum).unwrap();
        let radius = drawn.curve.tightest().radius().unwrap();
        assert!((radius.millimetres() - 150.0).abs() < 1e-9);
        let end = drawn.curve.end();
        let aside = (point - end.position).dot(end.tangent());
        assert!(aside.abs() < 1e-9, "{aside}");

        let plan = with_straight(&plan, at(200.0, 50.0), at(300.0, 50.0));
        let draw = |minimum| {
            let minimum = Some(Length::from_millimetres(minimum));
            plan.draw(at(100.0, 0.0), at(200.0, 50.0), REACH, minimum)
        };
        assert_eq!(draw(150.0), Err(Undrawn::TooTight));
        let drawn = draw(40.0).unwrap();
        assert!(drawn.curve.tightest().radius().unwrap().millimetres() >= 40.0);
    }

    #[test]
    fn no_track_turns_back_or_has_no_length() {
        let plan = line_of(1);
        assert_eq!(
            plan.draw(at(100.0, 0.0), at(50.0, 40.0), REACH, None),
            Err(Undrawn::NoWay)
        );
        assert_eq!(
            plan.draw(at(100.0, 0.0), at(101.0, 0.0), Length::ZERO, None)
                .unwrap()
                .end,
            None
        );
        assert_eq!(
            plan.draw(at(100.0, 0.0), at(100.0, 0.0), REACH, None),
            Err(Undrawn::NoWay)
        );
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
