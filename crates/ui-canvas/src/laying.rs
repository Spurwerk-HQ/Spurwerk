// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Flex track that is bent from one place to the next before it is laid (R-TRK-5).

use glam::DVec2;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_track::api::DrawnTrack;
use spwk_track::api::TrackPlan;
use spwk_track::api::Undrawn;

use crate::gesture::Snapping;
use crate::keyboard::Direction;

/// How far rounding may take a fixed start from the endpoint it lies at.
const ROUNDING: Length = Length::from_millimetres(1e-3);

/// The flex track in hand, whose start lies fast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Laying {
    from: DVec2,
    to: DVec2,
    /// Whether the user moved the end in small steps, which snapping would undo.
    is_nudged: bool,
}

impl Laying {
    /// Track that begins at `start` and lies straight ahead for `length` until its end moves.
    pub(crate) fn new(start: Pose, length: Length) -> Self {
        Self {
            from: start.position,
            to: start.position + start.tangent() * length.millimetres(),
            is_nudged: false,
        }
    }

    /// The track as it would be laid, nowhere tighter than `minimum`.
    pub(crate) fn drawn(
        self,
        plan: &TrackPlan,
        snapping: Snapping,
        minimum: Option<Length>,
    ) -> Result<DrawnTrack, Undrawn> {
        let snapping = if self.is_nudged {
            Snapping::OFF
        } else {
            snapping
        };
        let to = snapping.drawn_to(plan, self.to);
        plan.draw(self.from, to, snapping.reach.unwrap_or(ROUNDING), minimum)
    }

    /// Where the end is held.
    pub(crate) const fn end(self) -> DVec2 {
        self.to
    }

    /// Holds the end at `point`.
    pub(crate) const fn follow(&mut self, point: DVec2) {
        self.to = point;
        self.is_nudged = false;
    }

    /// Moves the end by `distance` in millimetres and keeps it there.
    pub(crate) fn nudge(&mut self, distance: DVec2, plan: &TrackPlan, snapping: Snapping) {
        if !self.is_nudged {
            self.to = snapping.drawn_to(plan, self.to);
        }
        self.to += distance;
        self.is_nudged = true;
    }

    /// Takes the end to the nearest free end of the plan in the quarter around `direction`.
    pub(crate) fn go(&mut self, direction: Direction, plan: &TrackPlan) {
        let ends = plan.open_endpoints().map(|(_, at)| at.position);
        let ways = ends.filter_map(|at| {
            let way = at - self.to;
            let is_other = at != self.from && direction.leads(way);
            is_other.then_some((at, way.length()))
        });
        let nearest = ways.min_by(|(_, one), (_, other)| one.total_cmp(other));
        if let Some((at, _)) = nearest {
            self.follow(at);
        }
    }
}
