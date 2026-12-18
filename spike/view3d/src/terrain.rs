// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The ground of one cell: terrain as a height field that stays flat along the track, and the
//! benchwork under it. Plan coordinates are those of the layout, heights mm above the floor.

use crate::geom::{Aabb, distance_to_polyline};
use crate::math::Vec3;
use crate::mesh::{Mesh, Rgb, Vertex};

/// Terrain stays flat up to this distance from a track centre line.
pub const FLAT_MM: f64 = 45.0;
/// Hills reach their full height from this distance.
const HILL_MM: f64 = 160.0;
/// Hills fade out towards the board edge over this distance.
const EDGE_MM: f64 = 80.0;
const HILL_HEIGHT_MM: f64 = 140.0;
/// The flat terrain lies this far below the top of the board, under the ballast.
const SINK_MM: f64 = 0.3;
const BOARD_MM: f32 = 12.0;
const FASCIA_DEPTH_MM: f32 = 100.0;
const FASCIA_MM: f32 = 10.0;
const LEG_MM: f32 = 40.0;
const LEG_INSET_MM: f32 = 100.0;
const GRASS: Rgb = [92, 128, 62];
const HILLTOP: Rgb = [134, 150, 84];
const DIRT: Rgb = [125, 108, 86];
const BOARD: Rgb = [196, 170, 130];
const FASCIA: Rgb = [60, 62, 66];
const FLOOR: Rgb = [150, 142, 132];

/// The track centre lines of one cell, for distance queries.
pub struct TrackField {
    lines: Vec<(Aabb, Vec<[f64; 2]>)>,
}

impl TrackField {
    pub fn new(lines: Vec<Vec<[f64; 2]>>) -> Self {
        let lines = lines
            .into_iter()
            .map(|line| {
                let mut b = Aabb::EMPTY;
                for &p in &line {
                    b.add(p);
                }
                (b, line)
            })
            .collect();
        Self { lines }
    }

    /// Distance to the nearest centre line, at most `limit`.
    pub fn distance(&self, p: [f64; 2], limit: f64) -> f64 {
        let mut best = limit;
        for (b, line) in &self.lines {
            let outside = p[0] < b.min[0] - best
                || p[0] > b.max[0] + best
                || p[1] < b.min[1] - best
                || p[1] > b.max[1] + best;
            if !outside {
                best = best.min(distance_to_polyline(p, line));
            }
        }
        best
    }
}

/// The terrain of one board.
pub struct Ground<'a> {
    pub board: Aabb,
    /// Top of the board above the floor.
    pub base: f64,
    pub track: &'a TrackField,
}

/// Height above the floor and distance to the track at one point.
pub struct Sample {
    pub height: f64,
    pub track_distance: f64,
}

fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Rolling hills between 0 and `HILL_HEIGHT_MM`, from a few sine waves.
fn hill(p: [f64; 2]) -> f64 {
    let [x, y] = p;
    let v = (x * 0.0021 + 1.3).sin() * (y * 0.0017 + 0.4).cos()
        + 0.6 * (x * 0.0053 + y * 0.0041).sin()
        + 0.3 * (x * 0.011 - y * 0.009).sin();
    (v * 0.5 + 0.35).clamp(0.0, 1.0) * HILL_HEIGHT_MM
}

impl Ground<'_> {
    pub fn sample(&self, p: [f64; 2]) -> Sample {
        let d = self.track.distance(p, HILL_MM);
        let b = &self.board;
        let edge = (p[0] - b.min[0])
            .min(b.max[0] - p[0])
            .min(p[1] - b.min[1])
            .min(b.max[1] - p[1]);
        let rise = smoothstep(FLAT_MM, HILL_MM, d) * smoothstep(0.0, EDGE_MM, edge);
        Sample {
            height: self.base - SINK_MM + hill(p) * rise,
            track_distance: d,
        }
    }

    /// The terrain as a grid of about `grid` mm.
    pub fn mesh(&self, grid: f64) -> Mesh {
        let b = &self.board;
        let nx = ((b.max[0] - b.min[0]) / grid).ceil().max(1.0) as usize;
        let ny = ((b.max[1] - b.min[1]) / grid).ceil().max(1.0) as usize;
        let sx = (b.max[0] - b.min[0]) / nx as f64;
        let sy = (b.max[1] - b.min[1]) / ny as f64;
        let point = |i: usize, j: usize| [b.min[0] + i as f64 * sx, b.min[1] + j as f64 * sy];
        let samples: Vec<Sample> = (0..=ny)
            .flat_map(|j| (0..=nx).map(move |i| (i, j)))
            .map(|(i, j)| self.sample(point(i, j)))
            .collect();
        let h = |i: usize, j: usize| samples[j * (nx + 1) + i].height;

        let mut mesh = Mesh::default();
        for j in 0..=ny {
            for i in 0..=nx {
                let s = &samples[j * (nx + 1) + i];
                let dx = (h((i + 1).min(nx), j) - h(i.saturating_sub(1), j)) / (2.0 * sx);
                let dy = (h(i, (j + 1).min(ny)) - h(i, j.saturating_sub(1))) / (2.0 * sy);
                let rise = ((s.height - self.base) / HILL_HEIGHT_MM).clamp(0.0, 1.0) as f32;
                let color = if s.track_distance < FLAT_MM + 15.0 {
                    DIRT
                } else {
                    mix(GRASS, HILLTOP, rise)
                };
                let [x, y] = point(i, j);
                mesh.vertices.push(Vertex::new(
                    [x as f32, y as f32, s.height as f32],
                    [-dx as f32, -dy as f32, 1.0],
                    color,
                ));
            }
        }
        let row = nx as u32 + 1;
        for j in 0..ny as u32 {
            for i in 0..nx as u32 {
                let a = j * row + i;
                mesh.indices
                    .extend([a, a + 1, a + row + 1, a, a + row + 1, a + row]);
            }
        }
        mesh
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2])]
}

/// The board's underside, its fascia and, on the lowest level, its legs.
pub fn benchwork(board: &Aabb, base: f32, legs: bool) -> Mesh {
    let [x0, y0] = board.min.map(|v| v as f32);
    let [x1, y1] = board.max.map(|v| v as f32);
    let under = base - BOARD_MM;
    let low = base - FASCIA_DEPTH_MM;
    let top = base + 3.0;
    let mut m = Mesh::default();
    m.quad(
        [
            [x0, y0, under],
            [x1, y0, under],
            [x1, y1, under],
            [x0, y1, under],
        ],
        [0.0, 0.0, -1.0],
        BOARD,
    );
    let f = FASCIA_MM;
    for (min, max) in [
        ([x0, y0, low], [x1, y0 + f, top]),
        ([x0, y1 - f, low], [x1, y1, top]),
        ([x0, y0 + f, low], [x0 + f, y1 - f, top]),
        ([x1 - f, y0 + f, low], [x1, y1 - f, top]),
    ] {
        m.cuboid(min, max, FASCIA, true);
    }
    if legs {
        let r = LEG_MM / 2.0;
        let i = LEG_INSET_MM;
        for [cx, cy] in [
            [x0 + i, y0 + i],
            [x1 - i, y0 + i],
            [x0 + i, y1 - i],
            [x1 - i, y1 - i],
        ] {
            m.cuboid([cx - r, cy - r, 0.0], [cx + r, cy + r, low], BOARD, false);
        }
    }
    m
}

/// The room's floor around the layout.
pub fn floor(min: Vec3, max: Vec3) -> Mesh {
    let mut m = Mesh::default();
    m.quad(
        [
            [min[0], min[1], 0.0],
            [max[0], min[1], 0.0],
            [max[0], max[1], 0.0],
            [min[0], max[1], 0.0],
        ],
        [0.0, 0.0, 1.0],
        FLOOR,
    );
    m
}
