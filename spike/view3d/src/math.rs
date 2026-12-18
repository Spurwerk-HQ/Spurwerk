// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Vectors and 4 × 4 matrices in `f32`: world in millimetres with z up, right-handed view space
//! looking along −z, wgpu clip space with depth from 0 to 1.

pub type Vec3 = [f32; 3];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { a }
}

/// Column-major matrix: `self.0[column][row]`.
#[derive(Clone, Copy, Debug)]
pub struct Mat4(pub [[f32; 4]; 4]);

impl Mat4 {
    /// `self × other`.
    pub fn mul(&self, other: &Mat4) -> Mat4 {
        let mut r = [[0.0; 4]; 4];
        for (c, column) in r.iter_mut().enumerate() {
            for (row, value) in column.iter_mut().enumerate() {
                *value = (0..4).map(|k| self.0[k][row] * other.0[c][k]).sum();
            }
        }
        Mat4(r)
    }

    fn row(&self, i: usize) -> [f32; 4] {
        [self.0[0][i], self.0[1][i], self.0[2][i], self.0[3][i]]
    }

    /// The point `p` transformed, before the perspective division.
    pub fn transform(&self, p: Vec3) -> [f32; 4] {
        let mut out = [0.0; 4];
        for (i, value) in out.iter_mut().enumerate() {
            let r = self.row(i);
            *value = r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3];
        }
        out
    }

    /// View matrix of a camera at `eye` looking at `target`.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let f = normalize(sub(target, eye));
        let s = normalize(cross(f, up));
        let u = cross(s, f);
        Mat4([
            [s[0], u[0], -f[0], 0.0],
            [s[1], u[1], -f[1], 0.0],
            [s[2], u[2], -f[2], 0.0],
            [-dot(s, eye), -dot(u, eye), dot(f, eye), 1.0],
        ])
    }

    /// Perspective projection with reverse Z and no far plane: depth 1 at `near`, 0 at infinity.
    pub fn perspective_reverse_z(fov_y: f32, aspect: f32, near: f32) -> Mat4 {
        let f = 1.0 / (fov_y * 0.5).tan();
        Mat4([
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, 0.0, -1.0],
            [0.0, 0.0, near, 0.0],
        ])
    }

    /// Orthographic projection of the view-space box, depth 0 at `near` and 1 at `far`.
    pub fn orthographic(min: Vec3, max: Vec3) -> Mat4 {
        // View space looks along −z, so the box's near face is at z = max[2].
        let (near, far) = (-max[2], -min[2]);
        Mat4([
            [2.0 / (max[0] - min[0]), 0.0, 0.0, 0.0],
            [0.0, 2.0 / (max[1] - min[1]), 0.0, 0.0],
            [0.0, 0.0, -1.0 / (far - near), 0.0],
            [
                -(max[0] + min[0]) / (max[0] - min[0]),
                -(max[1] + min[1]) / (max[1] - min[1]),
                -near / (far - near),
                1.0,
            ],
        ])
    }
}

/// The side planes and the near plane of a reverse-Z view-projection, for culling boxes.
pub struct Frustum {
    planes: [[f32; 4]; 5],
}

impl Frustum {
    pub fn new(view_proj: &Mat4) -> Self {
        let r = |i| view_proj.row(i);
        let combine = |a: [f32; 4], b: [f32; 4], sign: f32| {
            [
                a[0] + sign * b[0],
                a[1] + sign * b[1],
                a[2] + sign * b[2],
                a[3] + sign * b[3],
            ]
        };
        let w = r(3);
        Self {
            planes: [
                combine(w, r(0), 1.0),
                combine(w, r(0), -1.0),
                combine(w, r(1), 1.0),
                combine(w, r(1), -1.0),
                // Reverse Z: depth z/w stays at most 1 in front of the near plane.
                combine(w, r(2), -1.0),
            ],
        }
    }

    /// Whether the box may be visible; boxes near a corner can pass although outside.
    pub fn intersects(&self, min: Vec3, max: Vec3) -> bool {
        self.planes.iter().all(|p| {
            let v = [
                if p[0] >= 0.0 { max[0] } else { min[0] },
                if p[1] >= 0.0 { max[1] } else { min[1] },
                if p[2] >= 0.0 { max[2] } else { min[2] },
            ];
            p[0] * v[0] + p[1] * v[1] + p[2] * v[2] + p[3] >= 0.0
        })
    }
}

/// Distance from `p` to the box; 0 inside it.
pub fn distance_to_box(p: Vec3, min: Vec3, max: Vec3) -> f32 {
    let d = [
        (min[0] - p[0]).max(0.0).max(p[0] - max[0]),
        (min[1] - p[1]).max(0.0).max(p[1] - max[1]),
        (min[2] - p[2]).max(0.0).max(p[2] - max[2]),
    ];
    length(d)
}
