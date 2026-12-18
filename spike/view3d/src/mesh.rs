// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Triangle meshes in world millimetres and the unit meshes that instances place.

use std::f32::consts::TAU;

use bytemuck::{Pod, Zeroable};

use crate::math::{Vec3, add, cross, dot, normalize, scale, sub};

/// An sRGB colour.
pub type Rgb = [u8; 3];

/// One mesh vertex; the layout matches `MeshIn` in `scene.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// Unit normal as `snorm8`, fourth component unused.
    pub normal: [i8; 4],
    pub color: [u8; 4],
}

/// One placed copy of a unit mesh; the layout matches `InstanceIn` in `scene.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    pub offset: [f32; 3],
    /// Rotation about the z axis in radians.
    pub yaw: f32,
    pub scale: [f32; 3],
    /// Multiplies the unit mesh's colour.
    pub tint: [u8; 4],
}

impl Instance {
    pub fn new(offset: Vec3, yaw: f32, scale: Vec3, tint: Rgb) -> Self {
        Self {
            offset,
            yaw,
            scale,
            tint: [tint[0], tint[1], tint[2], 255],
        }
    }

    /// A bound of the placed unit mesh, which spans −0.5 to 0.5 across and 0 to 1 up.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let r = 0.75 * self.scale[0].max(self.scale[1]);
        let o = self.offset;
        (
            [o[0] - r, o[1] - r, o[2]],
            [o[0] + r, o[1] + r, o[2] + self.scale[2]],
        )
    }
}

impl Vertex {
    pub fn new(pos: Vec3, normal: Vec3, color: Rgb) -> Self {
        let n = normalize(normal);
        let q = |c: f32| (c * 127.0).round() as i8;
        Self {
            pos,
            normal: [q(n[0]), q(n[1]), q(n[2]), 0],
            color: [color[0], color[1], color[2], 255],
        }
    }
}

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    fn base(&self) -> u32 {
        self.vertices.len() as u32
    }

    /// Adds a triangle, wound counter-clockwise as seen from the side its normals point to.
    pub fn triangle(&mut self, p: [Vec3; 3], n: [Vec3; 3], color: Rgb) {
        let b = self.base();
        let facing = dot(
            cross(sub(p[1], p[0]), sub(p[2], p[0])),
            add(add(n[0], n[1]), n[2]),
        );
        let order = if facing >= 0.0 { [0, 1, 2] } else { [0, 2, 1] };
        for i in 0..3 {
            self.vertices.push(Vertex::new(p[i], n[i], color));
        }
        self.indices.extend(order.map(|i| b + i));
    }

    /// Adds a planar quad with corners in order around its edge.
    pub fn quad(&mut self, p: [Vec3; 4], normal: Vec3, color: Rgb) {
        let b = self.base();
        for c in p {
            self.vertices.push(Vertex::new(c, normal, color));
        }
        let facing = dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), normal);
        let order = if facing >= 0.0 {
            [0, 1, 2, 0, 2, 3]
        } else {
            [0, 2, 1, 0, 3, 2]
        };
        self.indices.extend(order.map(|i| b + i));
    }

    /// Adds an axis-aligned box; `bottom` adds its bottom face too.
    pub fn cuboid(&mut self, min: Vec3, max: Vec3, color: Rgb, bottom: bool) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        self.quad(
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 0.0, 1.0],
            color,
        );
        self.quad(
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            [0.0, -1.0, 0.0],
            color,
        );
        self.quad(
            [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 1.0, 0.0],
            color,
        );
        self.quad(
            [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]],
            [-1.0, 0.0, 0.0],
            color,
        );
        self.quad(
            [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
            [1.0, 0.0, 0.0],
            color,
        );
        if bottom {
            self.quad(
                [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]],
                [0.0, 0.0, -1.0],
                color,
            );
        }
    }

    /// Sweeps `profile` along `path`. A path point is x, y, z and heading; a profile point is the
    /// offset to the left and the height, listed from the right side over the top to the left
    /// side, so that every edge faces outwards.
    pub fn extrude(&mut self, path: &[[f32; 4]], profile: &[[f32; 2]], color: Rgb) {
        let edges = profile.len().saturating_sub(1);
        if path.len() < 2 || edges == 0 {
            return;
        }
        let first = self.base();
        for &[x, y, z, heading] in path {
            let left = [-heading.sin(), heading.cos(), 0.0];
            for e in profile.windows(2) {
                let (du, dv) = (e[1][0] - e[0][0], e[1][1] - e[0][1]);
                let normal = add(scale(left, -dv), [0.0, 0.0, du]);
                for p in [e[0], e[1]] {
                    let pos = add([x, y, z + p[1]], scale(left, p[0]));
                    self.vertices.push(Vertex::new(pos, normal, color));
                }
            }
        }
        let per_section = 2 * edges as u32;
        for i in 0..path.len() as u32 - 1 {
            for k in 0..edges as u32 {
                let a0 = first + i * per_section + 2 * k;
                let a1 = a0 + per_section;
                self.indices.extend([a0, a1, a1 + 1, a0, a1 + 1, a0 + 1]);
            }
        }
    }

    pub fn append(&mut self, other: &Mesh) {
        let b = self.base();
        self.vertices.extend_from_slice(&other.vertices);
        self.indices.extend(other.indices.iter().map(|i| i + b));
    }

    /// Adds the sides of a cone around the z axis from `z0` up to its apex at `z1`.
    fn cone(&mut self, radius: f32, z0: f32, z1: f32, sides: usize, color: Rgb) {
        let h = z1 - z0;
        let at = |k: usize| {
            let a = TAU * k as f32 / sides as f32;
            (
                [radius * a.cos(), radius * a.sin(), z0],
                [a.cos() * h, a.sin() * h, radius],
            )
        };
        for k in 0..sides {
            let (p0, n0) = at(k);
            let (p1, n1) = at(k + 1);
            let apex_normal = normalize(add(n0, n1));
            self.triangle([p0, p1, [0.0, 0.0, z1]], [n0, n1, apex_normal], color);
        }
    }
}

/// The unit box: −0.5 to 0.5 across, 0 to 1 up, without its bottom.
pub fn unit_box(color: Rgb) -> Mesh {
    let mut m = Mesh::default();
    m.cuboid([-0.5, -0.5, 0.0], [0.5, 0.5, 1.0], color, false);
    m
}

/// A house with a gable roof whose ridge runs along x.
pub fn house() -> Mesh {
    const WALL: Rgb = [255, 255, 255];
    const ROOF: Rgb = [150, 70, 55];
    const EAVES: f32 = 0.7;
    let mut m = Mesh::default();
    m.cuboid([-0.5, -0.5, 0.0], [0.5, 0.5, EAVES], WALL, false);
    for side in [-1.0f32, 1.0] {
        let normal = normalize([0.0, side * 0.3, 0.55]);
        m.quad(
            [
                [-0.55, side * 0.56, EAVES - 0.02],
                [0.55, side * 0.56, EAVES - 0.02],
                [0.55, 0.0, 1.0],
                [-0.55, 0.0, 1.0],
            ],
            normal,
            ROOF,
        );
        let gable = [
            [side * 0.5, -0.5, EAVES],
            [side * 0.5, 0.5, EAVES],
            [side * 0.5, 0.0, 1.0],
        ];
        let n = [side, 0.0, 0.0];
        m.triangle(gable, [n, n, n], WALL);
    }
    m
}

/// A conifer of three stacked cones on a trunk.
pub fn tree() -> Mesh {
    const TRUNK: Rgb = [110, 80, 55];
    const NEEDLES: Rgb = [255, 255, 255];
    const SIDES: usize = 10;
    let mut m = Mesh::default();
    m.cuboid([-0.05, -0.05, 0.0], [0.05, 0.05, 0.3], TRUNK, false);
    m.cone(0.5, 0.2, 0.62, SIDES, NEEDLES);
    m.cone(0.38, 0.45, 0.84, SIDES, NEEDLES);
    m.cone(0.26, 0.68, 1.0, SIDES, NEEDLES);
    m
}

/// A light signal: mast and head.
pub fn signal() -> Mesh {
    const MAST: Rgb = [170, 170, 165];
    const HEAD: Rgb = [40, 40, 40];
    let mut m = Mesh::default();
    m.cuboid([-0.04, -0.04, 0.0], [0.04, 0.04, 0.75], MAST, false);
    m.cuboid([-0.12, -0.1, 0.7], [0.12, 0.1, 1.0], HEAD, true);
    m
}
