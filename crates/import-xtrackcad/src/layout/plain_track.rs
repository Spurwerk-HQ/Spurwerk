// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The curves of track that is no article.

use glam::DVec2;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::track_body::direction;
use crate::track_body::point;
use crate::words::Words;

/// Below this angle a curve without further turns is a full circle rather than nothing.
const SMALLEST_TURN: Angle = Angle::from_radians(1e-8);
/// Two exits of a turntable that lie this near to one line share a place of the bridge, in
/// millimetres.
const ON_ONE_LINE: f64 = 0.1;

/// The arc from the first end to the second, which begins against the direction of the first.
pub(super) fn arc(words: &mut Words<'_>, ends: &[Pose]) -> Option<Curve> {
    let [first, second] = ends else {
        return None;
    };
    let [x, y, _height, radius] = words.numbers()?;
    let turns = f64::from(words.index()?);
    let centre = point(x, y);
    let radius = Length::from_inches(radius.abs());
    let angle_to = |end: &Pose| Angle::from_radians((end.position - centre).to_angle());
    let start = angle_to(first);
    // The first end looks back along the arc, a quarter turn behind the radius if it turns left.
    let side = if (first.direction - start).radians().sin() > 0.0 {
        Side::Right
    } else {
        Side::Left
    };
    let (turn, tangent) = match side {
        Side::Left => (angle_to(second) - start, start + Angle::QUARTER_TURN),
        Side::Right => (start - angle_to(second), start - Angle::QUARTER_TURN),
    };
    let full = Angle::FULL_TURN.radians();
    let part = turn.radians().rem_euclid(full);
    let is_closed = turns == 0.0 && part < SMALLEST_TURN.radians();
    let turned = if is_closed { full } else { part + turns * full };
    let outwards = Pose::new(centre, start).tangent();
    let start = Pose::new(centre + outwards * radius.millimetres(), tangent);
    Curve::arc(start, radius, side, Angle::from_radians(turned)).ok()
}

/// A stretch of the cubic parabola `offset = distance³ / (6 · radius · length)`, which a Bézier
/// represents exactly.
pub(super) fn easement(words: &mut Words<'_>) -> Option<Curve> {
    let [from, to, radius, length] = words.numbers()?;
    let is_flipped = words.flags()? != 0;
    let bends_left = words.flags()? != 0;
    let is_s_curve = words.flags()? != 0;
    let [x, y, _height, bearing] = words.numbers()?;
    if radius <= 0.0 || length <= 0.0 {
        return None;
    }
    let (start, end) = match (is_s_curve, is_flipped) {
        (true, _) => (from, -to),
        (false, true) => (to, from),
        (false, false) => (from, to),
    };
    let side = if bends_left { 1.0 } else { -1.0 };
    let steepness = side / (6.0 * radius * length);
    let third = (end - start) / 3.0;
    let on_curve = |along: f64| point(along, steepness * along.powi(3));
    let control = |along: f64, step: f64| {
        point(
            along + step,
            steepness * along * along * (along + 3.0 * step),
        )
    };
    let points = [
        on_curve(start),
        control(start, third),
        control(end, -third),
        on_curve(end),
    ];
    let curve = Curve::bezier(Bezier(points)).ok()?;
    Some(curve.placed(Placement::new(point(x, y), direction(bearing))))
}

/// The ways over the bridge of a turntable: one from each exit straight across the pit.
pub(super) fn turntable(words: &mut Words<'_>, ends: &[Pose]) -> Option<TrackGeometry> {
    let [x, y, _height, radius] = words.numbers()?;
    let centre = point(x, y);
    let exits: Vec<DVec2> = if ends.is_empty() {
        vec![centre + DVec2::X * Length::from_inches(radius).millimetres()]
    } else {
        ends.iter().map(|end| end.position).collect()
    };
    let across = |exit: DVec2| centre * 2.0 - exit;
    let mut positions = Vec::new();
    for (index, exit) in exits.iter().enumerate() {
        let mut earlier = exits.iter().take(index);
        if earlier.any(|other| other.distance(across(*exit)) <= ON_ONE_LINE) {
            continue;
        }
        let bridge = Curve::between(*exit, across(*exit)).ok()?;
        positions.push(((index + 1).to_string(), vec![vec![bridge]]));
    }
    TrackGeometry::new(ends.to_vec(), positions).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(x: f64, y: f64, bearing: f64) -> Pose {
        Pose::new(point(x, y), direction(bearing))
    }

    fn degrees(curve: &Curve) -> f64 {
        let turned = curve.length() / Length::from_inches(1.0);
        turned.to_degrees()
    }

    #[test]
    fn an_arc_follows_the_directions_of_its_ends() {
        let right = end(1.0, 0.0, 180.0);
        let top = end(0.0, 1.0, 270.0);
        let away = [end(1.0, 0.0, 0.0), end(0.0, 1.0, 90.0)];
        for (ends, turns, expected) in [
            ([right, top], 0, 90.0),
            ([top, right], 0, 90.0),
            ([right, top], 2, 810.0),
            (away, 0, 270.0),
        ] {
            let line = format!("0 0 0 1 {turns}");
            let curve = arc(&mut Words::new(&line), &ends).unwrap();
            assert!((degrees(&curve) - expected).abs() < 1e-6, "{ends:?}");
            assert!(curve.end().position.distance(ends[1].position) < 1e-9);
        }
    }

    #[test]
    fn ends_at_one_place_close_the_circle() {
        let ends = [end(1.0, 0.0, 180.0), end(1.0, 0.0, 0.0)];
        let circle = arc(&mut Words::new("0 0 0 1 0"), &ends).unwrap();
        assert!((degrees(&circle) - 360.0).abs() < 1e-6);
    }

    #[test]
    fn the_middle_of_an_easement_lies_on_the_parabola() {
        // North from the origin, bent to the right.
        let curve = easement(&mut Words::new("2 6 10 8 0 0 0 0 0 0 0")).unwrap();
        let on_parabola = point(64.0 / 480.0, 4.0);
        assert!(curve.nearest(on_parabola).distance.millimetres() < 1e-6);
        for line in ["2 6 0 8 0 0 0 0 0 0 0", "2 6 10 8 0 0"] {
            assert_eq!(easement(&mut Words::new(line)), None);
        }
    }

    #[test]
    fn the_bridge_joins_exits_that_face_each_other() {
        let ends = [
            end(0.0, 5.0, 0.0),
            end(5.0, 0.0, 90.0),
            end(0.0, -5.0, 180.0),
        ];
        let table = turntable(&mut Words::new("0 0 0 5 1"), &ends).unwrap();
        let joined: Vec<_> = table
            .routes()
            .map(|route| [route.from(), route.to()].map(|end| end.map(|end| end.0)))
            .collect();
        assert_eq!(joined, [[Some(0), Some(2)], [Some(1), None]]);
        let without = turntable(&mut Words::new("0 0 0 5 0"), &[]).unwrap();
        assert_eq!(without.routes().count(), 1);
    }
}
