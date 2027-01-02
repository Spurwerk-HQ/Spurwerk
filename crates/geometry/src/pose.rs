// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A place with a direction.

use glam::DVec2;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

/// A position in the plane and the direction in which something leaves it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    /// Millimetres in layout space.
    pub position: DVec2,
    /// Against the clock from the x axis.
    pub direction: Angle,
}

impl Pose {
    /// The pose at `position` that looks along `direction`.
    #[must_use]
    pub const fn new(position: DVec2, direction: Angle) -> Self {
        Self {
            position,
            direction,
        }
    }

    /// The unit vector along the direction.
    #[must_use]
    pub fn tangent(self) -> DVec2 {
        DVec2::from_angle(self.direction.radians())
    }

    /// The unit vector to the left of the direction.
    #[must_use]
    pub fn left(self) -> DVec2 {
        self.tangent().perp()
    }

    /// The same place, looking back.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self::new(
            self.position,
            (self.direction + Angle::HALF_TURN).normalised(),
        )
    }

    /// The pose `distance` to the left, or to the right when it is negative.
    #[must_use]
    pub fn shifted(self, distance: Length) -> Self {
        Self::new(
            self.position + self.left() * distance.millimetres(),
            self.direction,
        )
    }

    /// Whether both coordinates and the direction are finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.position.is_finite() && self.direction.is_finite()
    }
}
