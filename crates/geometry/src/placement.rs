// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Moving, turning and mirroring.

use glam::DVec2;
use spwk_shared_kernel::api::Angle;

use crate::pose::Pose;
use crate::reach::is_place;

/// How something drawn at the origin lies on the layout: mirrored if so, then turned, then moved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placement {
    offset: DVec2,
    rotation: Angle,
    is_mirrored: bool,
}

impl Placement {
    /// Where things were drawn.
    pub const IDENTITY: Self = Self {
        offset: DVec2::ZERO,
        rotation: Angle::ZERO,
        is_mirrored: false,
    };

    /// Turns by `rotation` about the origin, then moves by `offset`.
    #[must_use]
    pub const fn new(offset: DVec2, rotation: Angle) -> Self {
        Self {
            offset,
            rotation,
            is_mirrored: false,
        }
    }

    /// The same placement of the mirror image, which has left and right swapped along the x axis.
    #[must_use]
    pub const fn mirrored(self) -> Self {
        Self {
            is_mirrored: !self.is_mirrored,
            ..self
        }
    }

    /// The placement, without a mirror, that lays `from` onto `onto`.
    #[must_use]
    pub fn aligning(from: Pose, onto: Pose) -> Self {
        let rotation = (onto.direction - from.direction).normalised();
        let turned = DVec2::from_angle(rotation.radians()).rotate(from.position);
        Self::new(onto.position - turned, rotation)
    }

    /// The turn by `angle` about `point`.
    #[must_use]
    pub fn turning(point: DVec2, angle: Angle) -> Self {
        Self::aligning(Pose::new(point, Angle::ZERO), Pose::new(point, angle))
    }

    /// The way from the origin.
    #[must_use]
    pub const fn offset(self) -> DVec2 {
        self.offset
    }

    /// The turn about the origin.
    #[must_use]
    pub const fn rotation(self) -> Angle {
        self.rotation
    }

    /// Whether left and right are swapped.
    #[must_use]
    pub const fn is_mirrored(self) -> bool {
        self.is_mirrored
    }

    /// Whether every value is finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.offset.is_finite() && self.rotation.is_finite()
    }

    /// Whether it lays the origin within reach; the shape itself may end behind that.
    #[must_use]
    pub fn is_within_reach(self) -> bool {
        is_place(self.offset) && self.rotation.is_finite()
    }

    /// Where `point` lies.
    #[must_use]
    pub fn point(self, point: DVec2) -> DVec2 {
        let drawn = if self.is_mirrored {
            DVec2::new(point.x, -point.y)
        } else {
            point
        };
        DVec2::from_angle(self.rotation.radians()).rotate(drawn) + self.offset
    }

    /// Where `pose` lies.
    #[must_use]
    pub fn pose(self, pose: Pose) -> Pose {
        let drawn = if self.is_mirrored {
            -pose.direction
        } else {
            pose.direction
        };
        Pose::new(
            self.point(pose.position),
            (drawn + self.rotation).normalised(),
        )
    }

    /// The placement that takes this one back.
    #[must_use]
    pub fn inverse(self) -> Self {
        let turned = Self {
            offset: DVec2::ZERO,
            rotation: if self.is_mirrored {
                self.rotation
            } else {
                -self.rotation
            },
            is_mirrored: self.is_mirrored,
        };
        Self {
            offset: turned.point(-self.offset),
            ..turned
        }
    }

    /// This placement, then `next`.
    #[must_use]
    pub fn then(self, next: Self) -> Self {
        let rotation = if next.is_mirrored {
            -self.rotation
        } else {
            self.rotation
        };
        Self {
            offset: next.point(self.offset),
            rotation: (rotation + next.rotation).normalised(),
            is_mirrored: self.is_mirrored != next.is_mirrored,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn placements() -> impl Strategy<Value = Placement> {
        (-1e4..1e4, -1e4..1e4, -360.0..360.0, any::<bool>()).prop_map(
            |(x, y, degrees, is_mirrored)| {
                let placement = Placement::new(DVec2::new(x, y), Angle::from_degrees(degrees));
                if is_mirrored {
                    placement.mirrored()
                } else {
                    placement
                }
            },
        )
    }

    fn poses() -> impl Strategy<Value = Pose> {
        (-1e4..1e4, -1e4..1e4, -180.0..180.0)
            .prop_map(|(x, y, degrees)| Pose::new(DVec2::new(x, y), Angle::from_degrees(degrees)))
    }

    fn assert_same(left: Pose, right: Pose) {
        assert!(left.position.abs_diff_eq(right.position, 1e-7));
        assert!(left.tangent().abs_diff_eq(right.tangent(), 1e-12));
    }

    proptest! {
        #[test]
        fn a_chain_equals_its_steps(
            first in placements(), second in placements(), pose in poses(),
        ) {
            assert_same(first.then(second).pose(pose), second.pose(first.pose(pose)));
        }

        #[test]
        fn the_inverse_takes_a_placement_back(placement in placements(), pose in poses()) {
            assert_same(placement.inverse().pose(placement.pose(pose)), pose);
            assert_same(placement.pose(placement.inverse().pose(pose)), pose);
        }

        #[test]
        fn aligning_lays_one_pose_onto_the_other(from in poses(), onto in poses()) {
            assert_same(Placement::aligning(from, onto).pose(from), onto);
        }
    }

    #[test]
    fn a_turn_keeps_its_centre() {
        let centre = DVec2::new(100.0, 50.0);
        let turn = Placement::turning(centre, Angle::QUARTER_TURN);
        assert!(turn.point(centre).abs_diff_eq(centre, 1e-9));
        let right = turn.point(centre + DVec2::X);
        assert!(right.abs_diff_eq(centre + DVec2::Y, 1e-9));
    }

    #[test]
    fn a_mirror_swaps_left_and_right() {
        let left = Pose::new(DVec2::new(10.0, 5.0), Angle::from_degrees(30.0));
        let right = Placement::IDENTITY.mirrored().pose(left);
        assert_same(
            right,
            Pose::new(DVec2::new(10.0, -5.0), Angle::from_degrees(-30.0)),
        );
    }
}
