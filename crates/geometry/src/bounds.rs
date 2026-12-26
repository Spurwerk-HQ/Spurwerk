// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Rectangles around things.

use glam::DVec2;

/// The smallest upright rectangle around some points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    least: DVec2,
    greatest: DVec2,
}

impl Bounds {
    /// The rectangle around `points`, or `None` without a point.
    #[must_use]
    pub fn around(points: impl IntoIterator<Item = DVec2>) -> Option<Self> {
        points.into_iter().map(Self::at).reduce(Self::union)
    }

    /// The rectangle that is only `point`.
    #[must_use]
    pub const fn at(point: DVec2) -> Self {
        Self {
            least: point,
            greatest: point,
        }
    }

    /// The corner at the lower left.
    #[must_use]
    pub const fn least(self) -> DVec2 {
        self.least
    }

    /// The corner at the upper right.
    #[must_use]
    pub const fn greatest(self) -> DVec2 {
        self.greatest
    }

    /// Width and height.
    #[must_use]
    pub fn size(self) -> DVec2 {
        self.greatest - self.least
    }

    /// The middle.
    #[must_use]
    pub fn centre(self) -> DVec2 {
        self.least.midpoint(self.greatest)
    }

    /// The rectangle around both.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        Self {
            least: self.least.min(other.least),
            greatest: self.greatest.max(other.greatest),
        }
    }

    /// The rectangle with `margin` more on every side.
    #[must_use]
    pub fn grown(self, margin: f64) -> Self {
        Self {
            least: self.least - DVec2::splat(margin),
            greatest: self.greatest + DVec2::splat(margin),
        }
    }

    /// Whether `point` lies inside or on the edge.
    #[must_use]
    pub fn contains(self, point: DVec2) -> bool {
        point.cmpge(self.least).all() && point.cmple(self.greatest).all()
    }

    /// Whether the two share at least a point.
    #[must_use]
    pub fn meets(self, other: Self) -> bool {
        self.least.cmple(other.greatest).all() && other.least.cmple(self.greatest).all()
    }
}
