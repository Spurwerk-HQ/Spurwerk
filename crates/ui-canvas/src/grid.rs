// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dots that help to estimate distances (design system 14 §2).

use glam::DVec2;
use spwk_shared_kernel::api::Length;

/// Dots closer than this on the screen are left out, in points.
const LEAST_GAP: f64 = 8.0;
/// Every dot of this number is a major one.
const MAJOR: f64 = 5.0;

/// The dots that are seen at a scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Grid {
    /// The distance of the minor dots in millimetres, if they are seen.
    pub(crate) minor: Option<f64>,
    /// The distance of the major dots in millimetres, if they are seen.
    pub(crate) major: Option<f64>,
    /// The place of the middle of the view in the square of four major dots.
    pub(crate) phase: DVec2,
}

impl Grid {
    /// No dots at all.
    pub(crate) const HIDDEN: Self = Self {
        minor: None,
        major: None,
        phase: DVec2::ZERO,
    };

    /// The dots at a distance of `spacing` around `centre`, at `scale` points per millimetre.
    pub(crate) fn new(spacing: Length, centre: DVec2, scale: f64) -> Self {
        let minor = spacing.millimetres();
        let major = minor * MAJOR;
        let seen = |step: f64| (step * scale >= LEAST_GAP).then_some(step);
        Self {
            minor: seen(minor),
            major: seen(major),
            phase: centre.rem_euclid(DVec2::splat(major)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_that_lie_too_close_are_left_out() {
        let spacing = Length::from_millimetres(50.0);
        let grid = |scale| Grid::new(spacing, DVec2::new(-60.0, 260.0), scale);
        assert_eq!(grid(1.0).minor, Some(50.0));
        assert_eq!(grid(0.1).minor, None);
        assert_eq!(grid(0.1).major, Some(250.0));
        assert_eq!(grid(0.01).major, None);
        assert_eq!(grid(1.0).phase, DVec2::new(190.0, 10.0));
    }
}
