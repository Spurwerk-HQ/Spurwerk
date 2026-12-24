// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a drag with the pointer does.

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::TrackPlan;

/// A drag that is going on. Points are on the plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Gesture {
    /// Draws a rectangle whose objects are selected.
    Band { from: DVec2, to: DVec2 },
    /// Moves the selected objects.
    Move { from: DVec2, to: DVec2 },
    /// Draws track.
    Draw { from: DVec2, to: DVec2 },
}

/// Whether moved objects are drawn to free endpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Snapping {
    /// Within this distance in millimetres.
    Within(Length),
    Off,
}

impl Snapping {
    /// The distance within which objects are drawn to an endpoint.
    pub(crate) const fn reach(self) -> Length {
        match self {
            Self::Within(reach) => reach,
            Self::Off => Length::ZERO,
        }
    }
}

/// Where moved objects are held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Held {
    pub(crate) movement: Placement,
    /// What they join there.
    pub(crate) joint: Option<Joint>,
}

/// The endpoint that held objects join.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Joint {
    /// The place on the plan.
    pub(crate) at: DVec2,
    /// The gap that snapping closes.
    pub(crate) gap: Length,
}

impl Gesture {
    /// Goes on to `point`.
    pub(crate) const fn follow(self, point: DVec2) -> Self {
        match self {
            Self::Band { from, .. } => Self::Band { from, to: point },
            Self::Move { from, .. } => Self::Move { from, to: point },
            Self::Draw { from, .. } => Self::Draw { from, to: point },
        }
    }

    /// Where the pieces are held, if the gesture moves them.
    pub(crate) fn held(
        self,
        plan: &TrackPlan,
        pieces: &BTreeSet<ObjectId>,
        snapping: Snapping,
    ) -> Option<Held> {
        let Self::Move { from, to } = self else {
            return None;
        };
        let movement = Placement::new(to - from, Angle::ZERO);
        let snap = match snapping {
            Snapping::Within(reach) => plan.snap_movement(pieces, movement, reach),
            Snapping::Off => None,
        };
        let joint = snap.and_then(|snap| {
            let at = plan.endpoint(snap.target)?.position;
            let own = movement.point(plan.endpoint(snap.own)?.position);
            let gap = Length::from_millimetres(own.distance(at));
            Some(Joint { at, gap })
        });
        Some(Held {
            movement: snap.map_or(movement, |snap| snap.movement),
            joint,
        })
    }
}
