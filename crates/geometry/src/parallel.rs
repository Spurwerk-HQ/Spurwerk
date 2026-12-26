// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Parallels of curves, as Béziers.

use glam::DVec2;
use spwk_shared_kernel::api::Length;

use crate::bezier::Cubic;
use crate::curve::Curve;
use crate::error::GeometryError;

/// Halvings after which a part is short enough for any tolerance in use.
const DEEPEST: u32 = 12;
/// Where the fit is compared with the parallel, as shares of the part.
const PROBES: [f64; 3] = [0.25, 0.5, 0.75];

/// Béziers that follow `curve` at `distance` to its left and stay within `tolerance`, both in
/// millimetres.
pub(crate) fn fitted(
    curve: &Curve,
    distance: f64,
    tolerance: f64,
) -> Result<Vec<Cubic>, GeometryError> {
    let mut fitted = Vec::new();
    let mut open = vec![(0.0, curve.length().millimetres(), 0)];
    while let Some((from, to, depth)) = open.pop() {
        let cubic = fit(curve, distance, from, to)?;
        if depth == DEEPEST || is_close(&cubic, curve, distance, (from, to), tolerance) {
            fitted.push(Cubic::new(cubic)?);
        } else {
            let middle = f64::midpoint(from, to);
            open.push((middle, to, depth + 1));
            open.push((from, middle, depth + 1));
        }
    }
    Ok(fitted)
}

/// The Bézier with the places, directions and speeds of the parallel at `from` and `to`.
fn fit(curve: &Curve, distance: f64, from: f64, to: f64) -> Result<[DVec2; 4], GeometryError> {
    let end = |along: f64| {
        let along = Length::from_millimetres(along);
        let curvature = curve.curvature_at(along).radians_per_millimetre();
        let speed = curvature.mul_add(-distance, 1.0);
        if speed <= 0.0 {
            return Err(GeometryError::BeyondCentre);
        }
        let pose = curve
            .pose_at(along)
            .shifted(Length::from_millimetres(distance));
        Ok((pose.position, pose.tangent() * (speed * (to - from) / 3.0)))
    };
    let (start, first) = end(from)?;
    let (finish, second) = end(to)?;
    Ok([start, start + first, finish - second, finish])
}

fn is_close(
    points: &[DVec2; 4],
    curve: &Curve,
    distance: f64,
    (from, to): (f64, f64),
    tolerance: f64,
) -> bool {
    PROBES.iter().all(|share| {
        let along = Length::from_millimetres((to - from).mul_add(*share, from));
        let wanted = curve
            .pose_at(along)
            .shifted(Length::from_millimetres(distance))
            .position;
        value(points, *share).distance(wanted) <= tolerance
    })
}

/// The point of the Bézier at `place` from 0 to 1.
fn value([start, first, second, end]: &[DVec2; 4], place: f64) -> DVec2 {
    let rest = 1.0 - place;
    *start * rest.powi(3)
        + *first * (3.0 * rest * rest * place)
        + *second * (3.0 * rest * place * place)
        + *end * place.powi(3)
}
