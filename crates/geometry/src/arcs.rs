// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Arcs by other measures than their start.

use glam::DVec2;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::curvature::Side;
use crate::curve::Curve;
use crate::error::GeometryError;
use crate::pose::Pose;

impl Curve {
    /// The arc about `centre` that begins in the direction `from` of it and turns by `angle` to
    /// `side`.
    ///
    /// # Errors
    ///
    /// The error says which value makes no curve.
    pub fn arc_around(
        centre: DVec2,
        radius: Length,
        from: Angle,
        side: Side,
        angle: Angle,
    ) -> Result<Self, GeometryError> {
        let start = centre + DVec2::from_angle(from.radians()) * radius.millimetres();
        let quarter = Angle::HALF_TURN * (0.5 * side.sign());
        Self::arc(Pose::new(start, from + quarter), radius, side, angle)
    }

    /// The arc of at most half a circle from one point to another that turns to `side`.
    ///
    /// # Errors
    ///
    /// The error says that the points coincide or lie further apart than the circle is wide.
    pub fn arc_between(
        start: DVec2,
        end: DVec2,
        radius: Length,
        side: Side,
    ) -> Result<Self, GeometryError> {
        let chord = end - start;
        let half_turn_sine = chord.length() / (2.0 * radius.millimetres());
        if !half_turn_sine.is_finite() {
            return Err(GeometryError::NotFinite);
        }
        if !(0.0..=1.0).contains(&half_turn_sine) {
            return Err(GeometryError::RadiusTooSmall);
        }
        let half_turn = half_turn_sine.asin();
        let direction = chord.to_angle() - half_turn * side.sign();
        let start = Pose::new(start, Angle::from_radians(direction));
        Self::arc(start, radius, side, Angle::from_radians(2.0 * half_turn))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, y: f64) -> DVec2 {
        DVec2::new(x, y)
    }

    #[test]
    fn an_arc_around_a_centre_keeps_its_distance() {
        let radius = Length::from_millimetres(100.0);
        let quarter = Angle::from_degrees(90.0);
        for (side, end) in [
            (Side::Left, at(10.0, 100.0)),
            (Side::Right, at(10.0, -100.0)),
        ] {
            let centre = at(10.0, 0.0);
            let arc = Curve::arc_around(centre, radius, Angle::ZERO, side, quarter).unwrap();
            assert!(arc.start().position.distance(at(110.0, 0.0)) < 1e-9);
            assert!(arc.end().position.distance(end) < 1e-9);
        }
    }

    #[test]
    fn an_arc_on_a_chord_turns_to_its_side() {
        let radius = Length::from_millimetres(100.0);
        let (start, end) = (at(0.0, 0.0), at(100.0, 100.0));
        for (side, middle) in [(Side::Left, 45.0_f64), (Side::Right, -45.0)] {
            let arc = Curve::arc_between(start, end, radius, side).unwrap();
            assert!(arc.end().position.distance(end) < 1e-9);
            let turn = arc.start().direction - Angle::from_degrees(45.0);
            assert!((turn.degrees() + middle).abs() < 1e-9);
        }
        let wide = Curve::arc_between(start, end, Length::from_millimetres(70.0), Side::Left);
        assert_eq!(wide, Err(GeometryError::RadiusTooSmall));
        assert!(Curve::arc_between(start, start, radius, Side::Left).is_err());
    }
}
