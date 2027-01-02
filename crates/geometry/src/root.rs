// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The search for the two measures of a curve that let it end at a given place.

use glam::DMat2;
use glam::DVec2;

use crate::error::GeometryError;

/// More steps than the search needs wherever there is such a curve.
const MOST_STEPS: u32 = 40;
/// How near the end has to come to its place, in millimetres.
const PRECISION: f64 = 1e-7;
/// The change of a measure that gives the slopes of the search.
const PROBE: f64 = 1e-4;

/// Newton's method for two measures from `first` on; `miss` tells how far the end lies from its
/// place. `None` means that the search finds nothing.
pub(crate) fn root(
    first: DVec2,
    miss: impl Fn(DVec2) -> Result<DVec2, GeometryError>,
) -> Result<Option<DVec2>, GeometryError> {
    let mut measures = first;
    for _ in 0..MOST_STEPS {
        let missed = miss(measures)?;
        if missed.length() <= PRECISION {
            return Ok(Some(measures));
        }
        let slope = |along: DVec2| Ok((miss(measures + along * PROBE)? - missed) / PROBE);
        let slopes = DMat2::from_cols(slope(DVec2::X)?, slope(DVec2::Y)?);
        let step = slopes.inverse() * missed;
        if !step.is_finite() {
            break;
        }
        measures -= step;
    }
    Ok(None)
}
