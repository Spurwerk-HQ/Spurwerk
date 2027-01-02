// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much can still be drawn as it is, and how much roughly.

use crate::points_left::PointsLeft;

/// The most points of lines and sleepers of the track of a plan, enough for about 10 km of hidden
/// track in H0, and those of track beyond that.
const TRACK_POINTS: usize = 2_000_000;
const ROUGH_TRACK_POINTS: usize = 500_000;

/// The most points of lines, letters and symbols over the track that a view draws as they are, and
/// as many again that it draws roughly, once for the plan and once for what the user works on. egui
/// puts all of them into one buffer for the graphics card, which takes at most 256 MiB.
const VIEW_POINTS: usize = 250_000;

/// How many points what is not drawn yet can have.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RoomLeft {
    /// For what is drawn as it is.
    pub(crate) fine: PointsLeft,
    /// For a simpler form of what found no room.
    pub(crate) rough: PointsLeft,
}

/// The points that something took.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Taken {
    pub(crate) fine: usize,
    pub(crate) rough: usize,
}

impl RoomLeft {
    /// The room for the track of a plan.
    pub(crate) const fn for_track() -> Self {
        Self {
            fine: PointsLeft::of(TRACK_POINTS),
            rough: PointsLeft::of(ROUGH_TRACK_POINTS),
        }
    }

    /// The room for what lies over the track in one view.
    pub(crate) const fn for_view() -> Self {
        Self {
            fine: PointsLeft::of(VIEW_POINTS),
            rough: PointsLeft::of(VIEW_POINTS),
        }
    }

    /// Whether there are `points` left for something that has no rougher form.
    pub(crate) const fn take(&mut self, points: usize) -> bool {
        self.fine.take(points) || self.rough.take(points)
    }

    /// Gives back what something took that is no longer drawn.
    pub(crate) const fn give_back(&mut self, taken: Taken) {
        self.fine.give_back(taken.fine);
        self.rough.give_back(taken.rough);
    }
}

impl Taken {
    pub(crate) const fn add(&mut self, more: Self) {
        self.fine += more.fine;
        self.rough += more.rough;
    }
}
