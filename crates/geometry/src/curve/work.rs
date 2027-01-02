// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much calculating with a curve takes, in units of about a nanosecond.

use spwk_shared_kernel::api::Length;

use super::Curve;
use super::Kind;
use crate::sweep::Sweep;

/// A place on a straight or an arc, and each interval that the integral along a clothoid has.
const EVEN_PLACE: u64 = 20;
const INTERVAL: u64 = 100;
/// A place on a Bézier, whose length is measured for it, and one that only its parameter gives.
const CUBIC_PLACE: u64 = 1_500;
const CUBIC_POINT: u64 = 10;
/// The place on a Bézier nearest to a point.
const CUBIC_NEAREST: u64 = 5_000;

impl Curve {
    /// What [`Self::pose_at`] takes.
    #[must_use]
    pub fn work_of_place(&self) -> u64 {
        match &self.0 {
            Kind::Sweep(sweep) => place(sweep),
            Kind::Cubic(_) => CUBIC_PLACE,
        }
    }

    /// What [`Self::nearest`] takes at most.
    #[must_use]
    pub fn work_of_nearest(&self) -> u64 {
        match &self.0 {
            Kind::Sweep(sweep) => place(sweep).saturating_mul(sweep.most_places_for_nearest()),
            Kind::Cubic(_) => CUBIC_NEAREST,
        }
    }

    /// What [`Self::polyline`] takes.
    pub(crate) fn work_of_polyline(&self, tolerance: Length) -> u64 {
        let point = match &self.0 {
            Kind::Sweep(sweep) => place(sweep),
            Kind::Cubic(_) => CUBIC_POINT,
        };
        point.saturating_mul(self.parts(tolerance).into())
    }
}

fn place(sweep: &Sweep) -> u64 {
    sweep.intervals().map_or(EVEN_PLACE, |intervals| {
        INTERVAL.saturating_mul(intervals.into())
    })
}
