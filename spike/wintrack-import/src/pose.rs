// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::f64::consts::{PI, TAU};

/// A position and a direction in the plane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    /// Horizontal position in millimetres.
    pub x: f64,
    /// Vertical position in millimetres, upwards.
    pub y: f64,
    /// Direction in radians, counter-clockwise.
    pub heading: f64,
}

impl Pose {
    /// The pose `local`, given relative to `self`, in the frame of `self`.
    #[must_use]
    pub fn place(self, local: Self) -> Self {
        let (sin, cos) = self.heading.sin_cos();
        Self {
            x: self.x + local.x * cos - local.y * sin,
            y: self.y + local.x * sin + local.y * cos,
            heading: normalize_angle(self.heading + local.heading),
        }
    }

    /// The pose that [`place`](Self::place) on `self` turns into `global`.
    #[must_use]
    pub fn relative(self, global: Self) -> Self {
        let (sin, cos) = self.heading.sin_cos();
        let (dx, dy) = (global.x - self.x, global.y - self.y);
        Self {
            x: dx * cos + dy * sin,
            y: dy * cos - dx * sin,
            heading: normalize_angle(global.heading - self.heading),
        }
    }

    /// The same position, looking the other way.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            heading: normalize_angle(self.heading + PI),
            ..self
        }
    }

    /// The distance between two positions in millimetres.
    #[must_use]
    pub fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

/// Maps an angle to the range from -π to π.
pub(crate) fn normalize_angle(angle: f64) -> f64 {
    let turned = (angle + PI).rem_euclid(TAU);
    turned - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_undoes_place() {
        let base = Pose {
            x: 3.0,
            y: -4.0,
            heading: 2.0,
        };
        let local = Pose {
            x: 228.0,
            y: 30.0,
            heading: -0.5,
        };
        let round_trip = base.relative(base.place(local));
        assert!(
            round_trip.distance(local) < 1e-9,
            "position changed: {round_trip:?}"
        );
        assert!(
            (round_trip.heading - local.heading).abs() < 1e-9,
            "heading: {round_trip:?}"
        );
    }
}
