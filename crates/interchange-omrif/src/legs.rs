// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Names the legs that begin at one end of a part.

use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;

use crate::file::Leg;

/// A leg off the straight is through only if it turns by less than this share of what the
/// mildest leg to the other side turns by; else neither is.
const THROUGH: f64 = 0.5;
/// The legs to the left, or to the right, from the one next to the through leg.
const LEFT: [Leg; 2] = [Leg::L, Leg::LL];
const RIGHT: [Leg; 2] = [Leg::R, Leg::RR];

/// The leg of each way from `points`, which looks away from the part, to the ends `towards`;
/// `None` if there are more ways than names.
pub(crate) fn names(points: Pose, towards: &[Pose]) -> Option<Vec<Leg>> {
    let ahead = points.reversed();
    // Positive to the left.
    let bearing = |end: &Pose| {
        let to = end.position - ahead.position;
        (Angle::from_radians(to.to_angle()) - ahead.direction)
            .normalised()
            .radians()
    };
    let mut bearings: Vec<(usize, f64)> = towards.iter().map(bearing).enumerate().collect();
    bearings.sort_by(|(_, one), (_, other)| one.abs().total_cmp(&other.abs()));
    let mut legs = vec![Leg::N; towards.len()];
    let (_, mildest) = *bearings.first()?;
    let mut others = bearings.iter().map(|(_, bearing)| *bearing);
    let is_through =
        !others.any(|other| other * mildest < 0.0 && mildest.abs() > other.abs() * THROUGH);
    let (mut left, mut right) = (LEFT.into_iter(), RIGHT.into_iter());
    for (way, bearing) in bearings.into_iter().skip(usize::from(is_through)) {
        let name = if bearing > 0.0 {
            left.next()
        } else {
            right.next()
        };
        *legs.get_mut(way)? = name?;
    }
    Some(legs)
}

#[cfg(test)]
mod tests {
    use glam::DVec2;

    use super::*;

    /// Points at the origin with the track ahead to the right.
    fn legs(towards: &[(f64, f64)]) -> Option<Vec<Leg>> {
        let points = Pose::default().reversed();
        let pose = |&(x, y): &(f64, f64)| Pose::new(DVec2::new(x, y), Angle::ZERO);
        let towards: Vec<_> = towards.iter().map(pose).collect();
        names(points, &towards)
    }

    #[test]
    fn the_straight_way_is_through_and_the_other_takes_its_side() {
        assert_eq!(
            legs(&[(200.0, 20.0), (200.0, 0.0)]),
            Some(vec![Leg::L, Leg::N])
        );
        assert_eq!(
            legs(&[(200.0, 0.0), (200.0, -20.0)]),
            Some(vec![Leg::N, Leg::R])
        );
    }

    #[test]
    fn of_two_curves_to_one_side_the_wider_is_through() {
        assert_eq!(
            legs(&[(200.0, 40.0), (200.0, 20.0)]),
            Some(vec![Leg::L, Leg::N])
        );
    }

    #[test]
    fn neither_leg_of_a_wye_is_through() {
        assert_eq!(
            legs(&[(200.0, 20.0), (200.0, -20.0)]),
            Some(vec![Leg::L, Leg::R])
        );
    }

    #[test]
    fn up_to_five_ways_have_a_name() {
        let five = [(9.0, 0.0), (9.0, 2.0), (9.0, 1.0), (9.0, -1.0), (9.0, -2.0)];
        let names = vec![Leg::N, Leg::LL, Leg::L, Leg::R, Leg::RR];
        assert_eq!(legs(&five), Some(names));
        let six = [five.as_slice(), &[(9.0, 3.0)]].concat();
        assert_eq!(legs(&six), None);
    }
}
