// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Pieces that snap beside track at the distances of their track system (R-TRK-22).

use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Shape;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::piece::Piece;
use crate::plan::TrackPlan;

/// Radii that differ by less are one radius of a system.
const SAME_RADIUS: Length = Length::from_millimetres(0.01);

/// How far tracks of one track system lie apart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackDistances {
    straight: Option<Length>,
    /// The radii of the curves in rising order.
    radii: Vec<Length>,
}

/// The place of a piece beside another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SideSnap {
    /// Where the piece goes.
    pub placement: Placement,
    /// The piece that it lies beside.
    pub piece: ObjectId,
    /// The distance between the two.
    pub distance: Length,
}

/// Where a piece begins beside track, and how far that is from where it is held.
struct Found {
    start: Pose,
    movement: f64,
    distance: Length,
}

impl TrackDistances {
    /// Straights lie `straight` apart, and curves have one of `radii`.
    #[must_use]
    pub fn new(straight: Option<Length>, radii: impl IntoIterator<Item = Length>) -> Self {
        let mut radii: Vec<_> = radii.into_iter().collect();
        radii.sort_by(Length::total_cmp);
        radii.dedup_by(|one, other| (*one - *other).abs() < SAME_RADIUS);
        Self { straight, radii }
    }

    /// Whether no radius of the system lies between these two.
    fn are_neighbours(&self, one: Length, other: Length) -> bool {
        let place = |radius: Length| {
            let is_same = |known: &Length| (*known - radius).abs() < SAME_RADIUS;
            self.radii.iter().position(is_same)
        };
        let places = place(one).zip(place(other));
        places.is_some_and(|(one, other)| one.abs_diff(other) == 1)
    }
}

impl TrackPlan {
    /// The place beside a piece of the plan for a straight or an arc that is held at `held` with
    /// its endpoint `lead`: a straight at the distance of the track system, an arc around the same
    /// centre as one with the next radius of the system. The ends lie side by side if they are
    /// close. `None` if the endpoint would move further than `reach`.
    #[must_use]
    pub fn snap_beside(
        &self,
        geometry: &TrackGeometry,
        lead: EndpointIndex,
        held: Placement,
        distances: &TrackDistances,
        reach: Length,
    ) -> Option<SideSnap> {
        let curves = geometry.curves();
        let ([curve], [_, _]) = (curves.as_slice(), geometry.endpoints()) else {
            return None;
        };
        let begins = geometry.endpoint(lead)?.position;
        let is_drawn_onwards =
            begins.distance(curve.start().position) <= begins.distance(curve.end().position);
        let own = if is_drawn_onwards {
            curve.placed(held)
        } else {
            curve.reversed().placed(held)
        };
        let found = self.pieces().filter_map(|piece| {
            let other = only_curve(piece)?;
            let found = beside(&own, &other, distances, reach.millimetres())?;
            (found.movement <= reach.millimetres()).then_some((found, piece.id))
        });
        let nearest = found.min_by(|(one, _), (other, _)| one.movement.total_cmp(&other.movement));
        let (found, piece) = nearest?;
        Some(SideSnap {
            placement: held.then(Placement::aligning(own.start(), found.start)),
            piece,
            distance: found.distance,
        })
    }
}

fn only_curve(piece: &Piece) -> Option<Curve> {
    if piece.endpoints().count() != 2 {
        return None;
    }
    let mut curves = piece.curves().into_iter();
    let curve = curves.next()?;
    curves.next().is_none().then_some(curve)
}

fn beside(own: &Curve, other: &Curve, distances: &TrackDistances, reach: f64) -> Option<Found> {
    let lead = own.start();
    let (start, distance) = match (own.shape(), other.shape()) {
        (Shape::Straight, Shape::Straight) => {
            let distance = distances.straight?;
            (beside_straight(own, other, distance, reach)?, distance)
        }
        (
            Shape::Arc {
                radius,
                side,
                angle,
            },
            Shape::Arc {
                radius: known,
                side: towards,
                angle: width,
            },
        ) if distances.are_neighbours(radius, known) => {
            // Both are looked at from the common centre, counter-clockwise from the first end.
            let first = match towards {
                Side::Left => other.start(),
                Side::Right => other.end().reversed(),
            };
            let around = Around {
                centre: first.position + first.left() * known.millimetres(),
                first: first.direction.radians() - std::f64::consts::FRAC_PI_2,
                width: width.radians().abs(),
            };
            let angle = angle.radians().abs() * side.sign();
            (
                around.start(lead, radius, angle, reach)?,
                (radius - known).abs(),
            )
        }
        _ => return None,
    };
    Some(Found {
        start,
        movement: start.position.distance(lead.position),
        distance,
    })
}

fn beside_straight(own: &Curve, other: &Curve, distance: Length, reach: f64) -> Option<Pose> {
    let (lead, line) = (own.start(), other.start());
    let way = lead.position - line.position;
    let is_along = lead.tangent().dot(line.tangent()) >= 0.0;
    let length = own.length().millimetres();
    let length = if is_along { length } else { -length };
    let along = way.dot(line.tangent());
    let along = side_by_side(along, length, other.length().millimetres(), reach)?;
    let side = way.dot(line.left()).signum();
    let offset = line.left() * (side * distance.millimetres());
    let position = line.position + line.tangent() * along + offset;
    let line = if is_along { line } else { line.reversed() };
    Some(Pose::new(position, line.direction))
}

/// An arc as seen from its centre, with angles in radians.
struct Around {
    centre: DVec2,
    /// The direction in which its first end lies.
    first: f64,
    width: f64,
}

impl Around {
    /// Where an arc of `radius` begins that goes on around the centre by `angle`, counter-clockwise
    /// if that is positive.
    fn start(&self, lead: Pose, radius: Length, angle: f64, reach: f64) -> Option<Pose> {
        let radius = radius.millimetres();
        let to_lead = (lead.position - self.centre).to_angle();
        let middle = self.width / 2.0;
        let from_middle = Angle::from_radians(to_lead - self.first - middle);
        let along = from_middle.normalised().radians() + middle;
        let along = side_by_side(along, angle, self.width, reach / radius)?;
        let direction = self.first + along;
        let quarter = std::f64::consts::FRAC_PI_2.copysign(angle);
        Some(Pose::new(
            self.centre + DVec2::from_angle(direction) * radius,
            Angle::from_radians(direction + quarter),
        ))
    }
}

/// Where a piece begins that is held at `along` beside one from 0 to `other` and goes on by `own`:
/// so that two ends lie side by side if they are within `reach`. `None` if the two hardly overlap.
fn side_by_side(along: f64, own: f64, other: f64, reach: f64) -> Option<f64> {
    let least = reach.min(own.abs() / 2.0).min(other / 2.0);
    let is_beside = |begin: &f64| {
        let (low, high) = (begin.min(begin + own), begin.max(begin + own));
        high.min(other) - low.max(0.0) >= least
    };
    let ends = [0.0, other, -own, other - own].into_iter();
    let ends = ends.filter(|begin| (begin - along).abs() <= reach);
    let nearest = ends
        .filter(is_beside)
        .min_by(|one, two| (one - along).abs().total_cmp(&(two - along).abs()));
    nearest.or_else(|| Some(along).filter(is_beside))
}
#[cfg(test)]
mod tests;
