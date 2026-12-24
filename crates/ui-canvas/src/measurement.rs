// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the ruler and the protractor measure. Nothing of it belongs to the Project.

use eframe::egui::Pos2;
use glam::DVec2;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_track::api::TrackPlan;

use crate::keyboard::Direction;

/// What the user measures with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Instrument {
    /// The distance and the direction between two points.
    Ruler,
    /// The angle between the ways from one point to two others.
    Protractor,
    /// The shortest way along the track between two points on it.
    TrackWay,
}

impl Instrument {
    /// How many points a measurement needs.
    const fn points(self) -> usize {
        match self {
            Self::Ruler | Self::TrackWay => 2,
            Self::Protractor => 3,
        }
    }
}

/// A measurement that the user makes point by point. Points are on the plan.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Measurement {
    instrument: Instrument,
    /// The points that are set.
    set: Vec<DVec2>,
    /// The point that is set next.
    next: DVec2,
    /// Where the pointer was last seen, since only its movement takes the next point along.
    pointer: Option<Pos2>,
}

/// What a measurement says so far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reading {
    /// No point is set; the first would lie here.
    Point(DVec2),
    /// The way between two points.
    Way([DVec2; 2]),
    /// The ways from a point to two others.
    Corner { at: DVec2, ways: [DVec2; 2] },
}

impl Measurement {
    pub(crate) const fn new(instrument: Instrument, start: DVec2, pointer: Option<Pos2>) -> Self {
        Self {
            instrument,
            set: Vec::new(),
            next: start,
            pointer,
        }
    }

    pub(crate) const fn instrument(&self) -> Instrument {
        self.instrument
    }

    /// The next point, or the last one once the measurement is complete.
    pub(crate) const fn next(&self) -> DVec2 {
        self.next
    }

    /// Whether every point is set, so that the next one begins another measurement.
    const fn is_complete(&self) -> bool {
        self.set.len() == self.instrument.points()
    }

    /// Whether the pointer has moved since the last call.
    pub(crate) fn has_moved(&mut self, pointer: Option<Pos2>) -> bool {
        let has_moved = pointer.is_some() && pointer != self.pointer;
        self.pointer = pointer.or(self.pointer);
        has_moved
    }

    /// Takes the next point to `point`; a complete measurement stays as it is.
    pub(crate) const fn follow(&mut self, point: DVec2) {
        if !self.is_complete() {
            self.next = point;
        }
    }

    /// Sets a point at `point`.
    pub(crate) fn set(&mut self, point: DVec2) {
        if self.is_complete() {
            self.set.clear();
        }
        self.next = point;
        self.set.push(point);
    }

    /// Goes on from where the keys left the next point; a complete measurement gives way to
    /// another one.
    pub(crate) fn nudge(&mut self, distance: DVec2) {
        if self.is_complete() {
            self.set.clear();
        }
        self.next += distance;
    }

    /// Goes to the nearest free end in the quarter around `direction`, and along the track also to
    /// the nearest joint.
    pub(crate) fn go(&mut self, direction: Direction, plan: &TrackPlan) {
        let ends = plan.open_endpoints().map(|(_, end)| end.position);
        let joints = (self.instrument == Instrument::TrackWay).then(|| plan.connections());
        let joints = joints.into_iter().flatten();
        let joints = joints.filter_map(|joint| Some(plan.endpoint(joint.ends()[0])?.position));
        let places = ends.chain(joints);
        let ways = places.map(|end| (end, end - self.next));
        let ahead = ways.filter(|(_, way)| direction.leads(*way));
        let nearest = ahead.min_by(|(_, one), (_, other)| one.length().total_cmp(&other.length()));
        if let Some((_, way)) = nearest {
            self.nudge(way);
        }
    }

    /// Takes the points away; returns whether there were any.
    pub(crate) fn clear(&mut self) -> bool {
        let had_points = !self.set.is_empty();
        self.set.clear();
        had_points
    }

    pub(crate) fn reading(&self) -> Reading {
        let next = (!self.is_complete()).then_some(self.next);
        let points: Vec<_> = self.set.iter().copied().chain(next).collect();
        match points.as_slice() {
            [] => Reading::Point(self.next),
            [at] => Reading::Point(*at),
            [from, to] => Reading::Way([*from, *to]),
            [at, one, other, ..] => Reading::Corner {
                at: *at,
                ways: [*one, *other],
            },
        }
    }
}

/// The direction from one point to another, against the clock from the right.
pub(crate) fn direction([from, to]: [DVec2; 2]) -> Angle {
    Angle::from_radians((to - from).to_angle())
}

/// The smaller angle between the ways from `at` to two points, counted from the first and negative
/// with the clock.
pub(crate) fn corner(at: DVec2, ways: [DVec2; 2]) -> Angle {
    let [one, other] = ways.map(|way| direction([at, way]));
    (other - one).normalised()
}

/// The way between two points as a pose at its start with its length.
pub(crate) fn along(ends: [DVec2; 2]) -> (Pose, Length) {
    let [from, to] = ends;
    let start = Pose::new(from, direction(ends));
    (start, Length::from_millimetres(from.distance(to)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_point_after_the_last_begins_anew() {
        let mut ruler = Measurement::new(Instrument::Ruler, DVec2::ZERO, None);
        assert_eq!(ruler.reading(), Reading::Point(DVec2::ZERO));
        ruler.set(DVec2::ZERO);
        ruler.follow(DVec2::X);
        assert_eq!(ruler.reading(), Reading::Way([DVec2::ZERO, DVec2::X]));
        ruler.set(DVec2::Y);
        ruler.follow(DVec2::X);
        assert_eq!(ruler.reading(), Reading::Way([DVec2::ZERO, DVec2::Y]));
        ruler.set(DVec2::ONE);
        assert_eq!(ruler.reading(), Reading::Way([DVec2::ONE, DVec2::ONE]));
        assert!(ruler.clear() && !ruler.clear());
    }

    #[test]
    fn a_corner_is_never_more_than_half_a_turn() {
        for (one, other, expected) in [
            (DVec2::X, DVec2::Y, 90.0),
            (DVec2::Y, DVec2::X, -90.0),
            (DVec2::new(-1.0, 1.0), DVec2::new(-1.0, -1.0), 90.0),
            (DVec2::X, DVec2::NEG_X, 180.0),
        ] {
            let angle = corner(DVec2::ZERO, [one, other]).degrees();
            assert!((angle - expected).abs() < 1e-9, "{one} {other}: {angle}");
        }
    }
}
