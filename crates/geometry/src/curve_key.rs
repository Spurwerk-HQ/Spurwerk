// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finding equal curves in a set.

use glam::DVec2;

use crate::curvature::Curvature;
use crate::curve::Bezier;
use crate::curve::Curve;
use crate::curve::Shape;

/// What two curves have in common if and only if they are equal, for a set to look them up by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CurveKey {
    is_bezier: bool,
    numbers: [[u64; 2]; 4],
}

impl CurveKey {
    /// The key of `curve`.
    #[must_use]
    pub fn of(curve: &Curve) -> Self {
        let bezier = match curve.shape() {
            Shape::Bezier(Bezier(points)) => Some(points),
            Shape::Straight | Shape::Arc { .. } | Shape::Clothoid { .. } => None,
        };
        let numbers = bezier.unwrap_or_else(|| {
            let (start, length) = (curve.start(), curve.length().millimetres());
            let [from, to] = curve
                .end_curvatures()
                .map(Curvature::radians_per_millimetre);
            let direction = DVec2::new(start.direction.radians(), length);
            [start.position, direction, DVec2::new(from, to), DVec2::ZERO]
        });
        // Adding zero gives both zeros the same bits.
        let bits = |number: f64| (number + 0.0).to_bits();
        Self {
            is_bezier: bezier.is_some(),
            numbers: numbers.map(|pair| pair.to_array().map(bits)),
        }
    }
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::Length;

    use super::*;
    use crate::pose::Pose;

    #[test]
    fn equal_curves_have_one_key() {
        let sweep = |y: f64, direction, curvature| {
            let start = Pose::new(DVec2::new(0.0, y), Angle::from_degrees(direction));
            let curvature = Curvature::per_millimetre(curvature);
            let length = Length::from_millimetres(10.0);
            Curve::clothoid(start, length, curvature, curvature).unwrap()
        };
        let bezier = |x| {
            let points = [0.0, 1.0, 2.0, x].map(|x| DVec2::new(x, 0.0));
            Curve::bezier(Bezier(points)).unwrap()
        };
        let curves = [
            sweep(0.0, 0.0, 0.0),
            sweep(-0.0, 0.0, -0.0),
            sweep(1.0, 0.0, 0.0),
            sweep(0.0, 1.0, 0.0),
            sweep(0.0, 0.0, 0.01),
            bezier(3.0),
            bezier(4.0),
            bezier(3.0),
        ];
        for one in &curves {
            for other in &curves {
                let is_equal = CurveKey::of(one) == CurveKey::of(other);
                assert_eq!(is_equal, one == other, "{one:?} {other:?}");
            }
        }
    }
}
