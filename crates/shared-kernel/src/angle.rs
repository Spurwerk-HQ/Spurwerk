// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Angles.

use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::f64::consts::TAU;
use std::ops::Add;
use std::ops::Mul;
use std::ops::Neg;
use std::ops::Sub;

/// An angle, positive against the clock, held in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Angle(f64);

impl Angle {
    /// No turn.
    pub const ZERO: Self = Self(0.0);
    /// A quarter of a turn.
    pub const QUARTER_TURN: Self = Self(FRAC_PI_2);
    /// Half a turn.
    pub const HALF_TURN: Self = Self(PI);
    /// A whole turn.
    pub const FULL_TURN: Self = Self(TAU);

    /// An angle of `value` radians.
    #[must_use]
    pub const fn from_radians(value: f64) -> Self {
        Self(value)
    }

    /// An angle of `value` degrees.
    #[must_use]
    pub const fn from_degrees(value: f64) -> Self {
        Self(value.to_radians())
    }

    /// The angle in radians.
    #[must_use]
    pub const fn radians(self) -> f64 {
        self.0
    }

    /// The angle in degrees.
    #[must_use]
    pub const fn degrees(self) -> f64 {
        self.0.to_degrees()
    }

    /// The angle without its sign.
    #[must_use]
    pub const fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Whether the angle is neither infinite nor undefined, in radians and in degrees.
    #[must_use]
    pub const fn is_finite(self) -> bool {
        // The number of degrees is the greater one.
        self.degrees().is_finite()
    }

    /// The same direction as an angle above -180° and up to 180°.
    #[must_use]
    pub fn normalised(self) -> Self {
        let turned = self.0.rem_euclid(TAU);
        Self(if turned > PI { turned - TAU } else { turned })
    }
}

impl Add for Angle {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Angle {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Neg for Angle {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<f64> for Angle {
    type Output = Self;

    fn mul(self, factor: f64) -> Self {
        Self(self.0 * factor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_has_one_normalised_angle() {
        for (degrees, normalised) in [
            (0.0, 0.0),
            (180.0, 180.0),
            (-180.0, 180.0),
            (270.0, -90.0),
            (725.0, 5.0),
        ] {
            let angle = Angle::from_degrees(degrees).normalised();
            assert!((angle.degrees() - normalised).abs() < 1e-9, "{degrees}");
        }
    }

    #[test]
    fn a_finite_angle_is_finite_in_degrees_too() {
        for (radians, is_finite) in [
            (-7.0, true),
            (1e306, true),
            (-1e307, false),
            (f64::MAX, false),
            (f64::INFINITY, false),
            (f64::NAN, false),
        ] {
            let angle = Angle::from_radians(radians);
            assert_eq!(angle.is_finite(), is_finite, "{radians}");
        }
    }
}
