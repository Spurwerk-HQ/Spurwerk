// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much can still be drawn over the track in one view.

use crate::points_left::PointsLeft;

/// The most points of lines, letters and symbols that a view draws as they are, and as many again
/// that it draws roughly, once for the plan and once for what the user works on. egui puts all of
/// them into one buffer for the graphics card, which takes at most 256 MiB.
const MOST_POINTS: usize = 250_000;

/// How many points what is not drawn yet can have in this view.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ViewPoints {
    /// For lines, letters and symbols as they are.
    pub(crate) fine: PointsLeft,
    /// For straight lines in place of those that found no room.
    pub(crate) rough: PointsLeft,
}

impl ViewPoints {
    /// Whether there are `points` left for something that has no rougher form.
    pub(crate) const fn take(&mut self, points: usize) -> bool {
        self.fine.take(points) || self.rough.take(points)
    }
}

impl Default for ViewPoints {
    fn default() -> Self {
        let most = PointsLeft::of(MOST_POINTS);
        Self {
            fine: most,
            rough: most,
        }
    }
}
