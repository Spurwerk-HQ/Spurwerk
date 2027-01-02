// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where curves cross.

use glam::DVec2;
use spwk_shared_kernel::api::Length;

use crate::curve::Curve;

/// How closely straight pieces follow the curves in the search, in millimetres.
const SEARCH_TOLERANCE: f64 = 0.1;
/// Steps after which the search for one crossing has the precision of `f64`.
const REFINEMENTS: u32 = 12;
/// Two places closer than this along both curves are one crossing, in millimetres.
const SAME_PLACE: f64 = 0.01;

/// A point that two curves share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    /// Where the curves cross.
    pub position: DVec2,
    /// The length of the first curve up to the crossing.
    pub along_first: Length,
    /// The length of the second curve up to the crossing.
    pub along_second: Length,
}

/// The places where the two curves cross, in the order of the first.
///
/// Curves that lie on top of each other over a stretch have no crossing there.
#[must_use]
pub fn crossings(first: &Curve, second: &Curve) -> Vec<Crossing> {
    if !first.bounds().meets(second.bounds()) {
        return Vec::new();
    }
    let mut found: Vec<Crossing> = Vec::new();
    let others = pieces(second);
    for piece in pieces(first) {
        for other in &others {
            let crossing = piece
                .meets(other)
                .and_then(|(along, across)| refined(first, second, along, across));
            if let Some(crossing) = crossing
                && !found.iter().any(|known| is_same(known, &crossing))
            {
                found.push(crossing);
            }
        }
    }
    found.sort_by(|left, right| left.along_first.total_cmp(&right.along_first));
    found
}

/// A straight piece that stands for the curve between two lengths along it.
struct Piece {
    start: DVec2,
    end: DVec2,
    from: f64,
    to: f64,
}

impl Piece {
    /// Guesses the lengths along both curves at which the pieces meet, with room for the distance
    /// between a piece and its curve.
    fn meets(&self, other: &Self) -> Option<(f64, f64)> {
        let way = self.end - self.start;
        let other_way = other.end - other.start;
        let area = way.perp_dot(other_way);
        if area == 0.0 {
            return None;
        }
        let gap = other.start - self.start;
        let share = gap.perp_dot(other_way) / area;
        let other_share = gap.perp_dot(way) / area;
        (is_near_piece(share, way) && is_near_piece(other_share, other_way)).then(|| {
            (
                (self.to - self.from).mul_add(share, self.from),
                (other.to - other.from).mul_add(other_share, other.from),
            )
        })
    }
}

fn is_near_piece(share: f64, way: DVec2) -> bool {
    let room = 10.0 * SEARCH_TOLERANCE / way.length();
    (-room..=1.0 + room).contains(&share)
}

fn pieces(curve: &Curve) -> Vec<Piece> {
    let points = curve.polyline(Length::from_millimetres(SEARCH_TOLERANCE));
    let mut along = 0.0;
    let measured: Vec<f64> = points
        .windows(2)
        .map(|pair| match pair {
            [start, end] => start.distance(*end),
            _ => 0.0,
        })
        .collect();
    let scale = curve.length().millimetres() / measured.iter().sum::<f64>();
    points
        .windows(2)
        .zip(measured)
        .filter_map(|(pair, length)| {
            let [start, end] = pair else { return None };
            let from = along;
            along += length * scale;
            Some(Piece {
                start: *start,
                end: *end,
                from,
                to: along,
            })
        })
        .collect()
}

/// Newton's method from a guess, or `None` if it leads to no common point of the curves.
fn refined(first: &Curve, second: &Curve, along: f64, across: f64) -> Option<Crossing> {
    let (mut along, mut across) = (along, across);
    let limits = (first.length().millimetres(), second.length().millimetres());
    for _ in 0..REFINEMENTS {
        let here = first.pose_at(Length::from_millimetres(along));
        let there = second.pose_at(Length::from_millimetres(across));
        let area = here.tangent().perp_dot(there.tangent());
        if area == 0.0 {
            return None;
        }
        let gap = there.position - here.position;
        along = (along + gap.perp_dot(there.tangent()) / area).clamp(0.0, limits.0);
        across = (across + gap.perp_dot(here.tangent()) / area).clamp(0.0, limits.1);
    }
    let along = Length::from_millimetres(along);
    let across = Length::from_millimetres(across);
    let position = first.pose_at(along).position;
    let gap = position.distance(second.pose_at(across).position);
    (gap < SAME_PLACE).then_some(Crossing {
        position,
        along_first: along,
        along_second: across,
    })
}

fn is_same(left: &Crossing, right: &Crossing) -> bool {
    let is_close = |left: Length, right: Length| (left - right).abs().millimetres() < SAME_PLACE;
    is_close(left.along_first, right.along_first) && is_close(left.along_second, right.along_second)
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::Angle;

    use super::*;
    use crate::curvature::Side;
    use crate::pose::Pose;

    fn millimetres(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    #[test]
    fn two_straights_cross_once() {
        let first = Curve::between(DVec2::new(-10.0, 0.0), DVec2::new(10.0, 0.0)).unwrap();
        let second = Curve::between(DVec2::new(0.0, -5.0), DVec2::new(0.0, 5.0)).unwrap();
        let found = crossings(&first, &second);
        assert_eq!(found.len(), 1);
        assert!(found[0].position.abs_diff_eq(DVec2::ZERO, 1e-9));
        assert!((found[0].along_first.millimetres() - 10.0).abs() < 1e-9);
        assert!((found[0].along_second.millimetres() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn a_straight_cuts_a_circle_twice() {
        let circle = Curve::arc(
            Pose::new(DVec2::new(0.0, -100.0), Angle::ZERO),
            millimetres(100.0),
            Side::Left,
            Angle::from_degrees(350.0),
        )
        .unwrap();
        let line = Curve::between(DVec2::new(-200.0, 60.0), DVec2::new(200.0, 60.0)).unwrap();
        let found = crossings(&line, &circle);
        assert_eq!(found.len(), 2);
        assert!(found[0].position.abs_diff_eq(DVec2::new(-80.0, 60.0), 1e-9));
        assert!(found[1].position.abs_diff_eq(DVec2::new(80.0, 60.0), 1e-9));
    }

    #[test]
    fn curves_apart_or_on_top_of_each_other_have_no_crossing() {
        let first = Curve::between(DVec2::ZERO, DVec2::new(100.0, 0.0)).unwrap();
        let beside = Curve::between(DVec2::new(0.0, 1.0), DVec2::new(100.0, 1.0)).unwrap();
        assert_eq!(crossings(&first, &beside), []);
        assert_eq!(crossings(&first, &first), []);
    }
}
