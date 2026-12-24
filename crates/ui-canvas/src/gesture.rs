// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a drag with the pointer does.

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::EndpointRef;
use spwk_track::api::Object;
use spwk_track::api::TrackPlan;

use crate::figure::Figure;

/// A drag that is going on. Points are on the plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Gesture {
    /// Draws a rectangle whose objects are selected.
    Band { from: DVec2, to: DVec2 },
    /// Moves the selected objects.
    Move { from: DVec2, to: DVec2 },
    /// Draws track.
    Draw { from: DVec2, to: DVec2 },
    /// Bends drawn track by this open end of it.
    Bend { end: EndpointRef, to: DVec2 },
    /// Draws a drawing object.
    Annotate {
        figure: Figure,
        from: DVec2,
        to: DVec2,
    },
}

/// Whether objects on the dots of the grid stay there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridSnap {
    /// Objects go anywhere.
    #[default]
    Off,
    /// What joins nothing goes to the nearest dot.
    On,
}

/// What draws moved objects to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Snapping {
    /// The distance within which free endpoints do so, or `None` if they do not.
    pub(crate) reach: Option<Length>,
    /// The distance of the dots that do so elsewhere, or `None` if they do not.
    pub(crate) grid: Option<Length>,
}

impl Snapping {
    pub(crate) const OFF: Self = Self {
        reach: None,
        grid: None,
    };

    /// The distance within which a free endpoint draws new track to it.
    pub(crate) fn reach(self) -> Length {
        self.reach.unwrap_or(Length::ZERO)
    }

    /// The dot next to `point`, or `point` itself while the dots draw nothing.
    pub(crate) fn on_grid(self, point: DVec2) -> DVec2 {
        self.grid.map_or(point, |grid| {
            let step = grid.millimetres();
            (point / step).round() * step
        })
    }

    /// Where a drawing object begins or ends that is drawn to `point`: at a free endpoint nearby, or
    /// else at the next dot.
    pub(crate) fn annotated_to(self, plan: &TrackPlan, point: DVec2) -> DVec2 {
        let end = plan.open_end_near(point, self.reach());
        end.map_or_else(|| self.on_grid(point), |(_, end)| end.position)
    }

    /// Where track begins or ends that is drawn to `point`: a free endpoint keeps it from the dots.
    pub(crate) fn drawn_to(self, plan: &TrackPlan, point: DVec2) -> DVec2 {
        if plan.open_end_near(point, self.reach()).is_some() {
            point
        } else {
            self.on_grid(point)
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
            Self::Bend { end, .. } => Self::Bend { end, to: point },
            Self::Annotate { figure, from, .. } => Self::Annotate {
                figure,
                from,
                to: point,
            },
        }
    }

    /// Where the objects are held, if the gesture moves them.
    pub(crate) fn held(
        self,
        plan: &TrackPlan,
        objects: &BTreeSet<ObjectId>,
        snapping: Snapping,
    ) -> Option<Held> {
        let Self::Move { from, to } = self else {
            return None;
        };
        let movement = Placement::new(to - from, Angle::ZERO);
        let reach = snapping.reach;
        let snap = reach.and_then(|reach| plan.snap_movement(objects, movement, reach));
        let joint = snap.and_then(|snap| {
            let at = plan.endpoint(snap.target)?.position;
            let own = movement.point(plan.endpoint(snap.own)?.position);
            let gap = Length::from_millimetres(own.distance(at));
            Some(Joint { at, gap })
        });
        let free = || {
            let held = objects.iter().filter_map(|id| plan.object(*id));
            let ends = held.flat_map(anchors);
            let distance = |end: &DVec2| end.distance_squared(from);
            let nearest = ends.min_by(|one, other| distance(one).total_cmp(&distance(other)));
            let shift = nearest.map_or(DVec2::ZERO, |end| {
                let end = movement.point(end);
                snapping.on_grid(end) - end
            });
            Placement::new(to - from + shift, Angle::ZERO)
        };
        Some(Held {
            movement: snap.map_or_else(free, |snap| snap.movement),
            joint,
        })
    }
}

/// The points of an object that the dots draw to them.
fn anchors(object: Object<'_>) -> Vec<DVec2> {
    match object {
        Object::Piece(piece) => piece.endpoints().map(|(_, end)| end.position).collect(),
        Object::Drawing(drawing) => drawing.shape.points(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_dot_draws_only_while_the_grid_is_on() {
        let grid = Some(Length::from_millimetres(50.0));
        let on = Snapping { reach: None, grid };
        let point = DVec2::new(74.0, -80.0);
        assert_eq!(on.on_grid(point), DVec2::new(50.0, -100.0));
        assert_eq!(Snapping::OFF.on_grid(point), point);
    }
}
