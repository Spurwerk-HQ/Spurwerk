// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The view camera, the sun and the camera the user drives in the interactive window.

use crate::math::{self, Mat4, Vec3};

/// Vertical field of view.
pub const FOV_Y: f32 = 55.0 * std::f32::consts::PI / 180.0;
/// Near plane; small enough for an H0 figure's eye height above the rails.
pub const NEAR_MM: f32 = 2.0;
const UP: Vec3 = [0.0, 0.0, 1.0];
/// Unit vector towards the sun: from the south-west, about 45° high.
pub const SUN: Vec3 = [-0.42, -0.55, 0.72];
/// Linear sky colour of the background and the fog.
pub const SKY: Vec3 = [0.30, 0.47, 0.75];
/// Fog density per millimetre: about 18 % at 10 m.
pub const FOG_PER_MM: f32 = 2.0e-5;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
}

impl Camera {
    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_reverse_z(FOV_Y, aspect, NEAR_MM).mul(&Mat4::look_at(
            self.eye,
            self.target,
            UP,
        ))
    }
}

/// The sun's orthographic projection that covers the box `min`..`max`.
pub fn light_view_proj(min: Vec3, max: Vec3) -> Mat4 {
    let centre = math::scale(math::add(min, max), 0.5);
    let reach = math::length(math::sub(max, min));
    let eye = math::add(centre, math::scale(math::normalize(SUN), reach));
    let view = Mat4::look_at(eye, centre, UP);
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for i in 0..8 {
        let corner = [
            if i & 1 == 0 { min[0] } else { max[0] },
            if i & 2 == 0 { min[1] } else { max[1] },
            if i & 4 == 0 { min[2] } else { max[2] },
        ];
        let p = view.transform(corner);
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    Mat4::orthographic(lo, hi).mul(&view)
}

/// A camera that orbits a target: drag turns, the wheel moves closer, W, A, S and D move the
/// target across the ground and Q and E down and up.
pub struct Orbit {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Orbit {
    pub fn camera(&self) -> Camera {
        let (cy, sy) = (self.yaw.cos(), self.yaw.sin());
        let (cp, sp) = (self.pitch.cos(), self.pitch.sin());
        let back = [cy * cp, sy * cp, sp];
        Camera {
            eye: math::add(self.target, math::scale(back, self.distance)),
            target: self.target,
        }
    }

    /// Applies one frame of input; `drag` in points, `zoom` as a factor, `step` as the unit
    /// vectors forward, right and up of the keys held.
    pub fn apply(&mut self, drag: [f32; 2], zoom: f32, step: Vec3) {
        const TURN_PER_POINT: f32 = 0.005;
        const PITCH_LIMIT: f32 = 1.55;
        const MOVE_PER_FRAME: f32 = 0.01;
        self.yaw -= drag[0] * TURN_PER_POINT;
        self.pitch = (self.pitch + drag[1] * TURN_PER_POINT).clamp(0.02, PITCH_LIMIT);
        self.distance = (self.distance / zoom).clamp(30.0, 40_000.0);
        let forward = [-self.yaw.cos(), -self.yaw.sin(), 0.0];
        let right = [forward[1], -forward[0], 0.0];
        let speed = self.distance * MOVE_PER_FRAME;
        let moved = math::add(
            math::add(math::scale(forward, step[0]), math::scale(right, step[1])),
            [0.0, 0.0, step[2]],
        );
        self.target = math::add(self.target, math::scale(moved, speed));
    }
}
