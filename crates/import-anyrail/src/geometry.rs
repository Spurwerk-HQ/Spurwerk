// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Turns the coordinates of a file into ours: millimetres with y upwards, and angles that begin
//! at the x axis. Both grow counter-clockwise.

use glam::DVec2;
use spwk_catalogue::api::is_gauge;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::ShapeKind;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::budget::Budget;
use crate::schema::Name;
use crate::schema::track;
use crate::value::Node;
use crate::value::ObjectId;

/// How many millimetres a centimetre has.
const CENTIMETRE: f64 = 10.0;
/// How far a point may lie from the corner of the plan, in centimetres.
const FARTHEST: f64 = 1e6;
/// How many points a cubic curve has.
const CUBIC: usize = 4;
/// How far a cubic curve may differ from the simpler curve that takes its place.
const SAME: Length = Length::from_millimetres(0.01);

pub(crate) fn length(centimetres: f64) -> Length {
    Length::from_millimetres(centimetres * CENTIMETRE)
}

pub(crate) fn direction(radians: f64) -> Angle {
    Angle::from_radians(radians) + Angle::QUARTER_TURN
}

/// The gauge of a line, unless no track can have it.
pub(crate) fn gauge(line: Node<'_>) -> Option<Length> {
    line.number(Name::Gauge)
        .map(length)
        .filter(|gauge| is_gauge(*gauge))
}

/// The point that an object with `x` and `y` stands for.
pub(crate) fn point(node: Node<'_>) -> Option<DVec2> {
    let [x, y] = [Name::X, Name::Y].map(|name| node.number(name));
    let point = DVec2::new(x?, -y?);
    (point.abs().max_element() <= FARTHEST).then_some(point * CENTIMETRE)
}

/// An end of track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct End {
    pub(crate) id: ObjectId,
    /// The place, looking away from the track.
    pub(crate) pose: Pose,
    pub(crate) height: Length,
}

impl End {
    pub(crate) fn read(node: Node<'_>) -> Option<Self> {
        let position = node.object(Name::Position)?;
        Some(Self {
            id: node.id,
            pose: Pose::new(point(position)?, direction(node.number(Name::Direction)?)),
            height: length(position.number(Name::Z)?),
        })
    }
}

/// What the numbers along a line count.
#[derive(Clone, Copy, Debug)]
enum Along {
    Centimetres,
    /// Radians on an arc of this radius.
    Radians(Length),
    /// Shares of a cubic curve, of which only the whole is used.
    Shares,
}

/// A line that vehicles run on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub(crate) id: ObjectId,
    pub(crate) curve: Curve,
    along: Along,
}

impl Line {
    /// Reads a line; `conversions` counts the cubic curves that are compared with simpler ones.
    pub(crate) fn read(node: Node<'_>, conversions: &mut Budget) -> Option<Self> {
        let class = node.class();
        let (curve, along) = if class == &track::CURVE {
            let arc = arc(node)?;
            let radius = length(node.number(Name::Radius)?);
            (arc, Along::Radians(radius))
        } else if class == &track::BEND {
            let points = points(node, Name::Points)?;
            (cubic(points.try_into().ok()?, conversions)?, Along::Shares)
        } else {
            (straight(node)?, Along::Centimetres)
        };
        Some(Self {
            id: node.id,
            curve,
            along,
        })
    }

    /// The part between two places in the numbers of the file, from the first to the second.
    pub(crate) fn part(&self, from: f64, to: f64) -> Option<Curve> {
        const WHOLE: [f64; 2] = [0.0, 1.0];
        let whole = self.curve.length();
        let place = |number: f64| match self.along {
            Along::Centimetres => Some(length(number)),
            Along::Radians(radius) => Some(radius * number),
            Along::Shares => WHOLE.contains(&number).then_some(whole * number),
        };
        let within = |place: Length| {
            Length::from_millimetres(place.millimetres().clamp(0.0, whole.millimetres()))
        };
        let [from, to] = [within(place(from)?), within(place(to)?)];
        if (from, to) == (Length::ZERO, whole) {
            return Some(self.curve);
        }
        if from <= to {
            self.curve.part(from, to).ok()
        } else {
            let part = self.curve.part(to, from).ok()?;
            Some(part.reversed())
        }
    }
}

/// Whether a straight begins and ends at one place, as that of a buffer stop that stands on the
/// track of another part.
pub(crate) fn is_point(straight: Node<'_>) -> bool {
    let [start, end] = [Name::Start, Name::End].map(|name| straight.object(name).and_then(point));
    start.is_some() && start == end
}

/// The straight from the start of an object to its end.
fn straight(node: Node<'_>) -> Option<Curve> {
    let start = point(node.object(Name::Start)?)?;
    Curve::between(start, point(node.object(Name::End)?)?).ok()
}

/// The arc of an object that tells its start, the direction there, its radius and its turn.
pub(crate) fn arc(node: Node<'_>) -> Option<Curve> {
    let start = point(node.object(Name::Start)?)?;
    let start = Pose::new(start, direction(node.number(Name::Direction)?));
    let radius = node.number(Name::Radius)?;
    let sweep = node.number(Name::Sweep)?;
    let side = if sweep < 0.0 { Side::Right } else { Side::Left };
    let turn = sweep.abs().min(Angle::FULL_TURN.radians());
    let angle = Angle::from_radians(turn);
    (radius <= FARTHEST)
        .then(|| Curve::arc(start, length(radius), side, angle).ok())
        .flatten()
}

/// The points of a cubic curve, of which there are at most four.
fn points(node: Node<'_>, name: Name) -> Option<Vec<DVec2>> {
    let is_cubic = node.count(name) <= CUBIC;
    is_cubic.then(|| node.objects(name).map(point).collect())?
}

/// The cubic curve with these points, or the straight or arc that it is within [`SAME`] as long as
/// `conversions` last.
fn cubic(points: [DVec2; CUBIC], conversions: &mut Budget) -> Option<Curve> {
    let cubic = Curve::bezier(Bezier(points)).ok()?;
    if conversions.spend(1).is_err() {
        return Some(cubic);
    }
    let simpler = [ShapeKind::Straight, ShapeKind::Arc].into_iter();
    let simpler = simpler.filter_map(|kind| cubic.converted(kind, SAME).ok());
    simpler.flatten().next().or(Some(cubic))
}

/// The curve of flexible track between its ends.
pub(crate) fn flexible(flex: Node<'_>, ends: [End; 2], conversions: &mut Budget) -> Option<Curve> {
    let [start, end] = ends.map(|end| end.pose.position);
    let mut points = points(flex, Name::ControlPoints)?;
    let single = [Name::FirstControl, Name::SecondControl];
    for control in single.into_iter().filter_map(|name| flex.object(name)) {
        points.push(point(control)?);
    }
    let points = match points.as_slice() {
        [first, second] => [start, *first, *second, end],
        [first, second, third, last] => [*first, *second, *third, *last],
        _other => return None,
    };
    cubic(points, conversions)
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Shape;

    use super::*;
    use crate::budget::TrackBudget;
    use crate::schema::basics::POINT;
    use crate::value::Objects;
    use crate::value::Value;

    #[test]
    fn so_many_bends_of_a_plan_become_simpler() {
        let mut objects = Objects::default();
        let points = [0.0, 1.0, 2.0, 3.0].map(|x| {
            let point = objects.add(&POINT).unwrap();
            objects.set(point, Name::X, Value::Number(x));
            objects.set(point, Name::Y, Value::Number(0.0));
            Value::Object(point)
        });
        let bend = objects.add(&track::BEND).unwrap();
        objects.set(bend, Name::Points, Value::List(points.to_vec()));
        let bend = objects.node(bend).unwrap();

        let mut conversions = TrackBudget::new().conversions;
        assert_eq!(conversions.spend(9_999), Ok(()));
        let lines = [(); 2].map(|()| Line::read(bend, &mut conversions).unwrap());
        let is_bent = lines.map(|line| matches!(line.curve.shape(), Shape::Bezier(_)));
        assert_eq!(is_bent, [false, true]);
    }
}
