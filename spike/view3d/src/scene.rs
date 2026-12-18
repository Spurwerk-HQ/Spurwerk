// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The 3D scene of the synthetic layout: one chunk per benchwork cell, holding its terrain,
//! benchwork, ballast and rails in one mesh and its sleepers, houses, trees and signals as
//! instances of unit meshes.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::geom::{Aabb, Segment};
use crate::layout::{CELLS_PER_LEVEL, Layout, ObjectKind, Piece};
use crate::math::Vec3;
use crate::mesh::{Instance, Mesh, Rgb};
use crate::terrain::{self, Ground, TrackField};

/// Top of the lowest level's boards above the floor.
const FIRST_LEVEL_MM: f64 = 900.0;
/// Vertical distance between the levels, which the plan stacks with a small offset.
const LEVEL_SPACING_MM: f64 = 400.0;
/// Chord tolerance of curved track.
const TOLERANCE_MM: f64 = 0.2;
/// Ballast bed: offset to the left and height above the board.
const BALLAST: [[f32; 2]; 4] = [[-24.0, 0.0], [-17.0, 4.0], [17.0, 4.0], [24.0, 0.0]];
/// Rail head: centre offset from the track centre, width, foot and top above the board.
const RAIL_OFFSET_MM: f32 = 8.75;
const RAIL_WIDTH_MM: f32 = 1.0;
const RAIL_FOOT_MM: f32 = 5.0;
const RAIL_TOP_MM: f32 = 7.5;
/// Sleepers: spacing along the track, size along, across and up, bottom above the board.
const SLEEPER_SPACING_MM: f64 = 7.5;
const SLEEPER_MM: [f32; 3] = [2.6, 30.0, 2.0];
const SLEEPER_BOTTOM_MM: f32 = 3.0;
const SIGNAL_MM: [f32; 3] = [25.0, 25.0, 60.0];
const SIGNAL_OFFSET_MM: f64 = 30.0;
const FLOOR_MARGIN_MM: f32 = 1500.0;
const BALLAST_COLOUR: Rgb = [138, 130, 118];
const RAIL_COLOUR: Rgb = [125, 105, 90];
const SLEEPER_COLOUR: Rgb = [92, 70, 52];
const WHITE: Rgb = [255, 255, 255];
const WALLS: [Rgb; 4] = [
    [235, 225, 205],
    [220, 200, 170],
    [205, 190, 180],
    [240, 235, 225],
];
const LEAVES: [Rgb; 3] = [[70, 110, 55], [60, 95, 50], [88, 122, 62]];

/// How much scenery each cell gets.
pub struct SceneOptions {
    pub terrain_grid_mm: f64,
    pub houses_per_cell: usize,
    pub trees_per_cell: usize,
}

/// The kinds of instanced unit meshes, in the order of `Chunk::instances`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sleeper,
    House,
    Tree,
    Signal,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Sleeper, Kind::House, Kind::Tree, Kind::Signal];
}

/// The scene of one benchwork cell.
pub struct Chunk {
    pub min: Vec3,
    pub max: Vec3,
    pub mesh: Mesh,
    /// Instances per `Kind`, indexed by `Kind as usize`.
    pub instances: [Vec<Instance>; 4],
}

pub struct Scene {
    pub chunks: Vec<Chunk>,
    pub floor: Mesh,
    pub min: Vec3,
    pub max: Vec3,
}

/// Top of the boards of `level` above the floor.
pub fn level_base(level: usize) -> f64 {
    FIRST_LEVEL_MM + level as f64 * LEVEL_SPACING_MM
}

/// Height of the rail tops on `level` above the floor.
pub fn rail_top(level: usize) -> f64 {
    level_base(level) + f64::from(RAIL_TOP_MM)
}

/// Builds the scene of `layout`.
pub fn build(layout: &Layout, options: &SceneOptions) -> Scene {
    let cells = layout.benchwork.len();
    let cell_of = |piece: &Piece| {
        let s = &piece.segments[0];
        let probe = s.pose_at(s.length() * 0.5).point();
        (0..cells)
            .filter(|c| c / CELLS_PER_LEVEL == piece.level)
            .min_by(|a, b| {
                rect_distance(&layout.benchwork[*a], probe)
                    .total_cmp(&rect_distance(&layout.benchwork[*b], probe))
            })
    };
    let mut pieces: Vec<Vec<usize>> = vec![Vec::new(); cells];
    let mut piece_cell = Vec::with_capacity(layout.pieces.len());
    for (i, piece) in layout.pieces.iter().enumerate() {
        let cell = cell_of(piece);
        if let Some(c) = cell {
            pieces[c].push(i);
        }
        piece_cell.push(cell);
    }
    let mut signals: Vec<Vec<usize>> = vec![Vec::new(); cells];
    for o in layout
        .objects
        .iter()
        .filter(|o| o.kind == ObjectKind::Signal)
    {
        if let Some(c) = piece_cell[o.piece] {
            signals[c].push(o.piece);
        }
    }

    let chunks: Vec<Chunk> = (0..cells)
        .map(|c| chunk(layout, c, &pieces[c], &signals[c], options))
        .collect();
    let e = &layout.extent;
    let m = FLOOR_MARGIN_MM;
    let floor_min = [e.min[0] as f32 - m, e.min[1] as f32 - m, 0.0];
    let floor_max = [e.max[0] as f32 + m, e.max[1] as f32 + m, 0.0];
    let (mut min, mut max) = (floor_min, floor_max);
    for c in &chunks {
        grow(&mut min, &mut max, c.min, c.max);
    }
    Scene {
        chunks,
        floor: terrain::floor(floor_min, floor_max),
        min,
        max,
    }
}

fn rect_distance(r: &Aabb, p: [f64; 2]) -> f64 {
    let dx = (r.min[0] - p[0]).max(0.0).max(p[0] - r.max[0]);
    let dy = (r.min[1] - p[1]).max(0.0).max(p[1] - r.max[1]);
    dx.hypot(dy)
}

fn grow(min: &mut Vec3, max: &mut Vec3, lo: Vec3, hi: Vec3) {
    for i in 0..3 {
        min[i] = min[i].min(lo[i]);
        max[i] = max[i].max(hi[i]);
    }
}

fn chunk(
    layout: &Layout,
    cell: usize,
    pieces: &[usize],
    signals: &[usize],
    options: &SceneOptions,
) -> Chunk {
    let level = cell / CELLS_PER_LEVEL;
    let board = layout.benchwork[cell];
    let base = level_base(level);
    let rail = |c: f32| {
        let w = RAIL_WIDTH_MM / 2.0;
        [
            [c - w, RAIL_FOOT_MM],
            [c - w, RAIL_TOP_MM],
            [c + w, RAIL_TOP_MM],
            [c + w, RAIL_FOOT_MM],
        ]
    };
    let mut mesh = Mesh::default();
    let mut sleepers = Vec::new();
    let mut lines = Vec::new();
    for &p in pieces {
        for seg in &layout.pieces[p].segments {
            let path = sample(seg, base as f32);
            mesh.extrude(&path, &BALLAST, BALLAST_COLOUR);
            mesh.extrude(&path, &rail(-RAIL_OFFSET_MM), RAIL_COLOUR);
            mesh.extrude(&path, &rail(RAIL_OFFSET_MM), RAIL_COLOUR);
            sleepers.extend(sleepers_along(seg, base as f32));
            lines.push(seg.flatten(1.0));
        }
    }
    let field = TrackField::new(lines);
    let ground = Ground {
        board,
        base,
        track: &field,
    };
    mesh.append(&ground.mesh(options.terrain_grid_mm));
    mesh.append(&terrain::benchwork(&board, base as f32, level == 0));
    let mut rng = Rng(cell as u64 + 1);
    let houses = houses(&ground, options.houses_per_cell, &mut rng);
    let trees = trees(&ground, &houses, options.trees_per_cell, &mut rng);
    let signals = signals
        .iter()
        .map(|&p| signal(&layout.pieces[p], base as f32))
        .collect();
    let instances = [sleepers, houses, trees, signals];

    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for v in &mesh.vertices {
        grow(&mut min, &mut max, v.pos, v.pos);
    }
    for i in instances.iter().flatten() {
        let (lo, hi) = i.bounds();
        grow(&mut min, &mut max, lo, hi);
    }
    Chunk {
        min,
        max,
        mesh,
        instances,
    }
}

/// Poses along a segment as x, y, z and heading, with chords within `TOLERANCE_MM`.
fn sample(seg: &Segment, z: f32) -> Vec<[f32; 4]> {
    let steps = match *seg {
        Segment::Line { .. } => 1,
        Segment::Arc { radius, sweep, .. } => {
            let step = 2.0 * (1.0 - TOLERANCE_MM / radius).clamp(-1.0, 1.0).acos();
            (sweep.abs() / step.max(1e-6)).ceil().max(1.0) as usize
        }
    };
    let length = seg.length();
    (0..=steps)
        .map(|i| {
            let p = seg.pose_at(length * i as f64 / steps as f64);
            [p.x as f32, p.y as f32, z, p.heading as f32]
        })
        .collect()
}

fn sleepers_along(seg: &Segment, base: f32) -> impl Iterator<Item = Instance> + '_ {
    let count = (seg.length() / SLEEPER_SPACING_MM).floor() as usize;
    (0..count).map(move |k| {
        let p = seg.pose_at((k as f64 + 0.5) * SLEEPER_SPACING_MM);
        Instance::new(
            [p.x as f32, p.y as f32, base + SLEEPER_BOTTOM_MM],
            p.heading as f32,
            SLEEPER_MM,
            SLEEPER_COLOUR,
        )
    })
}

/// A signal on the right of the start of the piece.
fn signal(piece: &Piece, base: f32) -> Instance {
    let s = &piece.segments[0];
    let p = s.pose_at(s.length().min(20.0)).shifted(-SIGNAL_OFFSET_MM);
    Instance::new(
        [p.x as f32, p.y as f32, base],
        p.heading as f32,
        SIGNAL_MM,
        WHITE,
    )
}

/// SplitMix64, so that every run places the same scenery.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / u64::MAX as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }

    fn point(&mut self, board: &Aabb, inset: f64) -> [f64; 2] {
        [
            self.range(board.min[0] + inset, board.max[0] - inset),
            self.range(board.min[1] + inset, board.max[1] - inset),
        ]
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[((self.next() * items.len() as f64) as usize).min(items.len() - 1)]
    }
}

/// Houses of H0 size on free ground, away from the track and from each other.
fn houses(ground: &Ground, count: usize, rng: &mut Rng) -> Vec<Instance> {
    let mut out: Vec<Instance> = Vec::new();
    for _ in 0..count * 40 {
        if out.len() == count {
            break;
        }
        let p = rng.point(&ground.board, 80.0);
        let size = [
            rng.range(60.0, 110.0),
            rng.range(45.0, 80.0),
            rng.range(55.0, 100.0),
        ];
        let reach = 0.5 * size[0].hypot(size[1]);
        let s = ground.sample(p);
        let free = out.iter().all(|h| {
            let other = 0.5 * f64::from(h.scale[0]).hypot(f64::from(h.scale[1]));
            (f64::from(h.offset[0]) - p[0]).hypot(f64::from(h.offset[1]) - p[1]) > reach + other
        });
        if s.track_distance > reach + 30.0 && free {
            let yaw = if rng.next() < 0.5 { 0.0 } else { FRAC_PI_2 } + rng.range(-0.15, 0.15);
            // On a slope the house stands on the lowest corner of its footprint's circle.
            let ground_z = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]]
                .iter()
                .map(|[dx, dy]| ground.sample([p[0] + dx * reach, p[1] + dy * reach]).height)
                .fold(s.height, f64::min);
            out.push(Instance::new(
                [p[0] as f32, p[1] as f32, (ground_z - 2.0) as f32],
                yaw as f32,
                size.map(|v| v as f32),
                rng.pick(&WALLS),
            ));
        }
    }
    out
}

/// Conifers on free ground, away from the track and the houses; they may overlap each other.
fn trees(ground: &Ground, houses: &[Instance], count: usize, rng: &mut Rng) -> Vec<Instance> {
    let mut out = Vec::new();
    for _ in 0..count * 20 {
        if out.len() == count {
            break;
        }
        let p = rng.point(&ground.board, 40.0);
        let height = rng.range(60.0, 140.0);
        let radius = 0.3 * height;
        let s = ground.sample(p);
        let clear_of_houses = houses.iter().all(|h| {
            let reach = 0.5 * f64::from(h.scale[0]).hypot(f64::from(h.scale[1]));
            (f64::from(h.offset[0]) - p[0]).hypot(f64::from(h.offset[1]) - p[1]) > reach + radius
        });
        if s.track_distance > radius + 28.0 && clear_of_houses {
            let width = (2.0 * radius) as f32;
            out.push(Instance::new(
                [p[0] as f32, p[1] as f32, (s.height - 2.0) as f32],
                rng.range(0.0, TAU) as f32,
                [width, width, height as f32],
                rng.pick(&LEAVES),
            ));
        }
    }
    out
}
