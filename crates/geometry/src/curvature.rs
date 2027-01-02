// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How tight a curve is.

use std::ops::Neg;

use spwk_shared_kernel::api::Length;

/// The side of a track, seen along its direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// Against the clock.
    Left,
    /// With the clock.
    Right,
}

impl Side {
    /// The other side.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// 1 for the left and -1 for the right.
    #[must_use]
    pub const fn sign(self) -> f64 {
        match self {
            Self::Left => 1.0,
            Self::Right => -1.0,
        }
    }
}

/// The turn per length of a curve, positive to the left, held per millimetre.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Curvature(f64);

impl Curvature {
    /// A straight.
    pub const STRAIGHT: Self = Self(0.0);

    /// The curvature of a circle of `radius` to `side`.
    #[must_use]
    pub fn from_radius(radius: Length, side: Side) -> Self {
        Self(side.sign() / radius.millimetres())
    }

    /// The curvature `value`, in radians per millimetre.
    #[must_use]
    pub const fn per_millimetre(value: f64) -> Self {
        Self(value)
    }

    /// The curvature in radians per millimetre.
    #[must_use]
    pub const fn radians_per_millimetre(self) -> f64 {
        self.0
    }

    /// The radius of the circle with this curvature, or `None` for a straight.
    #[must_use]
    pub fn radius(self) -> Option<Length> {
        (self.0 != 0.0).then(|| Length::from_millimetres(self.0.abs().recip()))
    }

    /// The side the curve turns to, or `None` for a straight.
    #[must_use]
    pub fn side(self) -> Option<Side> {
        if self.0 > 0.0 {
            Some(Side::Left)
        } else if self.0 < 0.0 {
            Some(Side::Right)
        } else {
            None
        }
    }
}

impl Neg for Curvature {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}
