// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How far a model reaches.

use glam::DVec2;
use spwk_shared_kernel::api::Length;

use crate::error::GeometryError;

/// The length in millimetres that a curve exceeds. It is the precision of lengths along a curve.
pub(crate) const LEAST_LENGTH: f64 = 1e-7;

/// The farthest place from either axis and the greatest length of a model: 10 km.
///
/// It leaves room for a line in full size and keeps the precision of curves far below what a drawing
/// shows.
pub const FARTHEST: Length = Length::from_millimetres(10_000_000.0);

/// Whether a point, in millimetres, lies within [`FARTHEST`] of both axes.
#[must_use]
pub fn is_place(point: DVec2) -> bool {
    is_distance(Length::from_millimetres(point.x)) && is_distance(Length::from_millimetres(point.y))
}

/// Whether a length is at most [`FARTHEST`], to either side.
#[must_use]
pub fn is_distance(length: Length) -> bool {
    length.abs() <= FARTHEST
}

/// Whether a length is above zero and at most [`FARTHEST`].
#[must_use]
pub fn is_size(length: Length) -> bool {
    length > Length::ZERO && length <= FARTHEST
}

/// `length`, in millimetres, if a curve can have it.
pub(crate) fn curve_length(length: f64) -> Result<f64, GeometryError> {
    if !length.is_finite() {
        Err(GeometryError::NotFinite)
    } else if length <= LEAST_LENGTH {
        Err(GeometryError::NoLength)
    } else if !is_distance(Length::from_millimetres(length)) {
        Err(GeometryError::OutOfReach)
    } else {
        Ok(length)
    }
}

/// `point`, in millimetres, if a curve can pass it.
pub(crate) fn curve_point(point: DVec2) -> Result<DVec2, GeometryError> {
    if !point.is_finite() {
        Err(GeometryError::NotFinite)
    } else if !is_place(point) {
        Err(GeometryError::OutOfReach)
    } else {
        Ok(point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEYOND: [f64; 4] = [10_000_000.1, 1e300, f64::INFINITY, f64::NAN];

    #[test]
    fn a_place_lies_within_reach_of_both_axes() {
        let far = FARTHEST.millimetres();
        assert!(is_place(DVec2::new(-far, far)));
        for value in BEYOND {
            assert!(!is_place(DVec2::new(value, 0.0)), "{value}");
            assert!(!is_place(DVec2::new(0.0, -value)), "{value}");
        }
    }

    #[test]
    fn a_size_is_above_zero() {
        assert!(is_size(FARTHEST));
        assert!(!is_size(Length::ZERO));
        assert!(is_distance(-FARTHEST));
        for value in BEYOND.map(Length::from_millimetres) {
            assert!(!is_size(value), "{value:?}");
            assert!(!is_distance(-value), "{value:?}");
        }
    }
}
