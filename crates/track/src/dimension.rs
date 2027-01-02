// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Dimension lines, whose ends hold on to the track that they measure (R-TRK-12).

use glam::DVec2;
use spwk_catalogue::api::EndpointIndex;
use spwk_geometry::api::Pose;
use spwk_geometry::api::is_place;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use crate::drawing_object::upright;
use crate::drawing_object::way;

/// The size of the marks at the ends of a dimension line as a share of the font size.
const TICK: f64 = 0.5;

/// A line that gives the distance of two points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dimension {
    /// The points.
    pub ends: [DVec2; 2],
    /// The place on the track that each point follows, if it lies on track.
    pub anchors: [Option<Anchor>; 2],
    /// How far the line runs to the left of the points, seen from the first to the second.
    pub offset: Length,
    /// The font size of the figures.
    pub text_size: Length,
}

/// A place on a piece, which moves with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    /// The piece.
    pub piece: ObjectId,
    /// The place on it.
    pub place: AnchorPlace,
}

/// Where on a piece an anchor holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnchorPlace {
    /// At an endpoint, wherever a change of the shape brings it.
    End(EndpointIndex),
    /// At a point on one of its curves, in millimetres about the origin of the piece.
    Within(DVec2),
}

impl Anchor {
    /// Whether the place lies within reach.
    pub(crate) fn is_valid(&self) -> bool {
        match self.place {
            AnchorPlace::End(_) => true,
            AnchorPlace::Within(at) => is_place(at),
        }
    }
}

impl Dimension {
    /// The font size of the figures of a new dimension line, and of new text beside it.
    pub const USUAL_TEXT_SIZE: Length = Length::from_millimetres(30.0);

    /// The distance of the points.
    #[must_use]
    pub fn length(&self) -> Length {
        let [from, to] = self.ends;
        Length::from_millimetres(from.distance(to))
    }

    /// The ends of the line that carries the figures.
    #[must_use]
    pub fn line(&self) -> [DVec2; 2] {
        let across = self.left() * self.offset.millimetres();
        self.ends.map(|end| end + across)
    }

    /// The middle of the line, looking the way in which its figures are read.
    #[must_use]
    pub fn middle(&self) -> Pose {
        let [from, to] = self.line();
        upright(Pose::new(from.midpoint(to), way(from, to)))
    }

    fn left(&self) -> DVec2 {
        let [from, to] = self.ends;
        (to - from).normalize_or(DVec2::X).perp()
    }

    pub(crate) fn lines(&self) -> Vec<Vec<DVec2>> {
        let [from, to] = self.line();
        let tick = self.text_size.millimetres() * TICK;
        let along = (to - from).normalize_or(DVec2::X);
        let slant = (along + self.left()) * (tick / 2.0);
        let beyond = self.left() * tick.copysign(self.offset.millimetres());
        let [first, second] = self.ends;
        vec![
            vec![from, to],
            vec![from - slant, from + slant],
            vec![to - slant, to + slant],
            vec![first, from + beyond],
            vec![second, to + beyond],
        ]
    }
}
