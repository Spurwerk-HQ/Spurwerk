// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Easements: clothoids between a straight or an arc and a tighter arc (R-TRK-4).

use glam::DMat2;
use glam::DVec2;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::curvature::Curvature;
use crate::curve::Curve;
use crate::curve::Shape;
use crate::error::GeometryError;
use crate::pose::Pose;

/// More steps than the search needs wherever an easement fits.
const MOST_STEPS: u32 = 40;
/// How near the far end has to come to its place, in millimetres.
const PRECISION: f64 = 1e-7;
/// Curvatures that differ by a smaller share count as equal.
const LEAST_CHANGE: f64 = 1e-6;
/// The change that gives the slopes of the search, in millimetres and as a share.
const PROBE: f64 = 1e-4;

/// A straight or an arc and a tighter arc with an easement between them, or without one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Easement {
    /// The flatter curve.
    pub entry: Curve,
    /// The clothoid, if there is one.
    pub transition: Option<Curve>,
    /// The tighter curve.
    pub exit: Curve,
}

impl Easement {
    /// Puts a clothoid of `length`, or none if it is zero, between `entry` and `exit`, which follow
    /// each other directly or on the two ends of the clothoid `transition`.
    ///
    /// The far ends of both curves keep their places and directions: `entry` gets another length and
    /// `exit` another length and radius.
    ///
    /// # Errors
    ///
    /// The error says that `exit` bends less than `entry` or just like it, that one of them has no constant
    /// radius or that there is no room for the clothoid.
    pub fn new(
        entry: &Curve,
        transition: Option<&Curve>,
        exit: &Curve,
        length: Length,
    ) -> Result<Self, GeometryError> {
        let wanted = Wanted::of(entry, transition, exit, length.millimetres().max(0.0))?;
        let before = transition.map_or(0.0, |curve| curve.length().millimetres());
        let mut entry_length = entry.length().millimetres() + (before - wanted.length) / 2.0;
        let mut share = 1.0;
        for _ in 0..MOST_STEPS {
            let miss = wanted.miss(entry_length, share)?;
            if miss.length() <= PRECISION {
                let made = wanted.made(entry_length, share)?;
                return if made.is_possible(entry, exit) {
                    Ok(made)
                } else {
                    Err(GeometryError::NoEasement)
                };
            }
            let slopes = DMat2::from_cols(
                (wanted.miss(entry_length + PROBE, share)? - miss) / PROBE,
                (wanted.miss(entry_length, share + PROBE)? - miss) / PROBE,
            );
            let step = slopes.inverse() * miss;
            if !step.is_finite() {
                break;
            }
            entry_length -= step.x;
            share -= step.y;
        }
        Err(GeometryError::NoEasement)
    }

    /// How far the circle of the tighter curve lies from the flatter one that it would touch
    /// without an easement.
    #[must_use]
    pub fn shift(&self) -> Length {
        let start = self.exit.start();
        let radius = signed_radius(&self.exit);
        let centre = start.position + start.left() * radius;
        let entry = self.entry.end();
        let from_entry = centre - entry.position;
        let curvature = self.entry.end_curvatures()[1].radians_per_millimetre();
        let distance = if curvature.abs() <= f64::EPSILON {
            from_entry.dot(entry.left()).abs() - radius.abs()
        } else {
            let outer = signed_radius(&self.entry);
            let apart = (from_entry - entry.left() * outer).length();
            (outer - radius).abs() - apart
        };
        Length::from_millimetres(distance.abs())
    }

    fn is_possible(&self, entry: &Curve, exit: &Curve) -> bool {
        let is_same_side = signed_radius(&self.exit) * signed_radius(exit) > 0.0;
        // A search that went once around finds curves far longer than those at the beginning.
        let most = entry.length() + exit.length();
        is_same_side && self.entry.length() <= most && self.exit.length() <= most * 2.0
    }
}

fn signed_radius(curve: &Curve) -> f64 {
    curve.end_curvatures()[0].radians_per_millimetre().recip()
}

/// What an easement has to reach.
struct Wanted {
    start: Pose,
    end: Pose,
    /// The curvatures of the flatter curve and of the tighter one before the change.
    curvatures: [f64; 2],
    /// The length of the clothoid.
    length: f64,
    /// The turn from `start` to `end`, whole turns included.
    turn: f64,
}

impl Wanted {
    fn of(
        entry: &Curve,
        transition: Option<&Curve>,
        exit: &Curve,
        length: f64,
    ) -> Result<Self, GeometryError> {
        let is_even = |curve: &Curve| matches!(curve.shape(), Shape::Straight | Shape::Arc { .. });
        if !is_even(entry) || !is_even(exit) {
            return Err(GeometryError::NoEasement);
        }
        let curvatures =
            [entry, exit].map(|curve| curve.end_curvatures()[0].radians_per_millimetre());
        let [flat, tight] = curvatures;
        let least = tight.abs() * LEAST_CHANGE;
        if tight.abs() + least < flat.abs() || (tight - flat).abs() <= least {
            return Err(GeometryError::NoEasement);
        }
        let turn = |curve: &Curve| {
            let [from, to] = curve
                .end_curvatures()
                .map(Curvature::radians_per_millimetre);
            curve.length().millimetres() * f64::midpoint(from, to)
        };
        let (start, end) = (entry.start(), exit.end());
        let turn = turn(entry) + transition.map_or(0.0, turn) + turn(exit);
        // Joints may have a small kink, which the new curves take up.
        let kinks = end.direction - start.direction - Angle::from_radians(turn);
        Ok(Self {
            start,
            end,
            curvatures,
            length,
            turn: turn + kinks.normalised().radians(),
        })
    }

    /// The curves for a length of the flatter one and a share of the tighter curvature; the turn
    /// decides on the length of the tighter one.
    fn made(&self, entry_length: f64, share: f64) -> Result<Easement, GeometryError> {
        let [flat, tight] = self.curvatures;
        let tight = tight * share;
        let turned = flat.mul_add(entry_length, f64::midpoint(flat, tight) * self.length);
        let exit_length = (self.turn - turned) / tight;
        if entry_length <= 0.0 || exit_length <= 0.0 {
            return Err(GeometryError::NoEasement);
        }
        let curve = |start, length, from, to| {
            let [from, to] = [from, to].map(Curvature::per_millimetre);
            Curve::clothoid(start, Length::from_millimetres(length), from, to)
        };
        let entry = curve(self.start, entry_length, flat, flat)?;
        let transition = if self.length > 0.0 {
            Some(curve(entry.end(), self.length, flat, tight)?)
        } else {
            None
        };
        let start = transition.map_or_else(|| entry.end(), |curve| curve.end());
        Ok(Easement {
            entry,
            transition,
            exit: curve(start, exit_length, tight, tight)?,
        })
    }

    /// How far the end of these curves lies from where it has to lie.
    fn miss(&self, entry_length: f64, share: f64) -> Result<DVec2, GeometryError> {
        let made = self.made(entry_length, share)?;
        Ok(made.exit.end().position - self.end.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curvature::Side;

    fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    fn arc(start: Pose, radius: f64, side: Side, degrees: f64) -> Curve {
        Curve::arc(start, mm(radius), side, Angle::from_degrees(degrees)).unwrap()
    }

    fn line(length: f64) -> Curve {
        Curve::straight(Pose::new(DVec2::ZERO, Angle::ZERO), mm(length)).unwrap()
    }

    fn assert_smooth(eased: &Easement, end: Pose) {
        let transition = eased.transition.unwrap();
        for (one, other) in [(eased.entry, transition), (transition, eased.exit)] {
            assert!(one.end().position.distance(other.start().position) < 1e-9);
            let step = one.end_curvatures()[1].radians_per_millimetre()
                - other.end_curvatures()[0].radians_per_millimetre();
            assert!(step.abs() < 1e-12);
        }
        assert!(eased.exit.end().position.distance(end.position) < 1e-6);
        let kink = (eased.exit.end().direction - end.direction).normalised();
        assert!(kink.abs().degrees() < 1e-6);
    }

    #[test]
    fn an_easement_bends_the_arc_more_and_keeps_the_far_ends() {
        let straight = line(500.0);
        let curve = arc(straight.end(), 600.0, Side::Right, 90.0);
        let eased = Easement::new(&straight, None, &curve, mm(360.0)).unwrap();
        assert_smooth(&eased, curve.end());
        let radius = eased.exit.end_curvatures()[0].radius().unwrap();
        assert!(radius < mm(600.0) && radius > mm(500.0), "{radius:?}");
        // The first term of the series for the shift of a clothoid.
        let shift = 360.0 * 360.0 / (24.0 * radius.millimetres());
        assert!((eased.shift().millimetres() - shift).abs() < 0.2);

        let transition = eased.transition.as_ref();
        let back = Easement::new(&eased.entry, transition, &eased.exit, Length::ZERO).unwrap();
        assert_eq!(back.transition, None);
        assert!((back.entry.length() - mm(500.0)).abs() < mm(1e-4));
        assert!(back.shift() < mm(1e-6));
    }

    #[test]
    fn arcs_of_two_radii_and_opposite_sides_are_eased_too() {
        let first = arc(Pose::new(DVec2::ZERO, Angle::ZERO), 900.0, Side::Left, 45.0);
        for (radius, side) in [
            (500.0, Side::Left),
            (500.0, Side::Right),
            (900.0, Side::Right),
        ] {
            let second = arc(first.end(), radius, side, 60.0);
            let eased = Easement::new(&first, None, &second, mm(150.0)).unwrap();
            assert_smooth(&eased, second.end());
            assert!(eased.shift() > Length::ZERO && eased.shift() < mm(20.0));
        }
    }

    #[test]
    fn without_room_or_a_change_of_curvature_there_is_no_easement() {
        let straight = line(100.0);
        let curve = arc(straight.end(), 400.0, Side::Left, 30.0);
        for (entry, exit, length) in [
            (&straight, &curve, 400.0),
            (&curve, &straight, 50.0),
            (&curve, &curve, 50.0),
        ] {
            let refused = Easement::new(entry, None, exit, mm(length));
            assert_eq!(refused, Err(GeometryError::NoEasement));
        }
    }
}
