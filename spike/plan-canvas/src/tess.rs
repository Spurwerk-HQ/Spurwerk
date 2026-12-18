// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tessellation of the layout into tiles of retained vertex data, done once with lyon.
//!
//! Vertices hold the point on the path and lyon's stroke normal, so the shader picks the width at
//! draw time: one buffer serves every zoom level.

use std::collections::BTreeMap;

use bytemuck::{Pod, Zeroable};
use lyon::math::{Angle, Point, point, vector};
use lyon::path::Path;
use lyon::tessellation::{
    BuffersBuilder, StrokeOptions, StrokeTessellator, StrokeVertex, StrokeVertexConstructor,
    VertexBuffers,
};

use crate::geom::{Aabb, Pose, Segment};
use crate::layout::{GAUGE, Layout, ObjectKind, Piece};

/// Sleeper pitch along the track.
pub const SLEEPER_PITCH: f64 = 6.5;
/// Edge length of a tile.
pub const TILE_SIZE: f64 = 500.0;

/// Vertex of a stroked line; the shader offsets `pos` by `normal` times the effective half width.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct LineVertex {
    pub pos: [f32; 2],
    pub normal: [f32; 2],
    /// Distance along the path in millimetres, for dashes.
    pub advance: f32,
    pub half_width_mm: f32,
    pub min_half_px: f32,
    /// Dash period in screen pixels; 0 draws solid.
    pub dash_px: f32,
    /// RGBA, 8 bits each, red in the low byte.
    pub color: u32,
}

/// One sleeper, drawn as an instanced quad.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SleeperInstance {
    pub pos: [f32; 2],
    pub dir: [f32; 2],
    pub color: u32,
}

#[derive(Clone, Copy)]
pub struct Style {
    half_width_mm: f32,
    min_half_px: f32,
    dash_px: f32,
    color: u32,
}

pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    u32::from_le_bytes([r, g, b, a])
}

const LEVEL_COLOURS: [u32; 4] = [
    rgba(0xe6, 0xe6, 0xe6, 0xff),
    rgba(0xc8, 0xb4, 0xff, 0xff),
    rgba(0x9f, 0xd3, 0xa8, 0xff),
    rgba(0xf0, 0xc6, 0x74, 0xff),
];
const POLARITY_A: u32 = rgba(0xf2, 0x8c, 0x28, 0xff);
const POLARITY_B: u32 = rgba(0x2e, 0xc4, 0xc4, 0xff);
const SLEEPER: u32 = rgba(0x5a, 0x4b, 0x3c, 0xff);
const SECONDARY: u32 = rgba(0x9a, 0xa0, 0xa6, 0xff);
const BLOCK: u32 = rgba(0x7f, 0xb2, 0xff, 0xff);
const SIGNAL: u32 = rgba(0xf4, 0x5b, 0x5b, 0xff);

fn level_colour(level: usize) -> u32 {
    LEVEL_COLOURS[level % LEVEL_COLOURS.len()]
}

pub type Mesh = VertexBuffers<LineVertex, u32>;

/// Retained geometry of one tile, positions relative to `origin`.
pub struct TileMesh {
    pub origin: [f64; 2],
    pub bounds: Aabb,
    /// Centre lines, drawn when the rails would lie closer than 3 dip (design system 14 §5).
    pub centre: Mesh,
    pub rails: Mesh,
    pub symbols: Mesh,
    pub sleepers: Vec<SleeperInstance>,
}

impl TileMesh {
    fn new(origin: [f64; 2]) -> Self {
        Self {
            origin,
            bounds: Aabb::EMPTY,
            centre: Mesh::new(),
            rails: Mesh::new(),
            symbols: Mesh::new(),
            sleepers: Vec::new(),
        }
    }
}

struct Ctor(Style);

impl StrokeVertexConstructor<LineVertex> for Ctor {
    fn new_vertex(&mut self, v: StrokeVertex) -> LineVertex {
        let p = v.position_on_path();
        let n = v.normal();
        LineVertex {
            pos: [p.x, p.y],
            normal: [n.x, n.y],
            advance: v.advancement(),
            half_width_mm: self.0.half_width_mm,
            min_half_px: self.0.min_half_px,
            dash_px: self.0.dash_px,
            color: self.0.color,
        }
    }
}

struct Stroker {
    tess: StrokeTessellator,
}

impl Stroker {
    fn path(&mut self, out: &mut Mesh, path: &Path, style: Style, tolerance: f32) {
        let options = StrokeOptions::tolerance(tolerance).with_line_width(1.0);
        // Paths are open and finite, so tessellation cannot fail; a failure would only drop a line.
        let _ =
            self.tess
                .tessellate_path(path, &options, &mut BuffersBuilder::new(out, Ctor(style)));
    }

    fn segment(&mut self, out: &mut Mesh, seg: &Segment, origin: [f64; 2], style: Style, tol: f32) {
        let mut b = Path::svg_builder();
        b.move_to(rel(seg.start().point(), origin));
        match *seg {
            Segment::Line { .. } => {
                b.line_to(rel(seg.end().point(), origin));
            }
            Segment::Arc { radius, sweep, .. } => {
                let centre = seg.centre().unwrap_or(seg.start().point());
                b.arc(
                    rel(centre, origin),
                    vector(radius as f32, radius as f32),
                    Angle::radians(sweep as f32),
                    Angle::zero(),
                );
            }
        }
        self.path(out, &b.build(), style, tol);
    }

    fn polyline(&mut self, out: &mut Mesh, points: &[[f64; 2]], origin: [f64; 2], style: Style) {
        let mut b = Path::svg_builder();
        let mut it = points.iter();
        if let Some(first) = it.next() {
            b.move_to(rel(*first, origin));
        }
        for p in it {
            b.line_to(rel(*p, origin));
        }
        self.path(out, &b.build(), style, 0.1);
    }

    fn circle(
        &mut self,
        out: &mut Mesh,
        centre: [f64; 2],
        radius: f64,
        origin: [f64; 2],
        s: Style,
    ) {
        let mut b = Path::svg_builder();
        b.move_to(rel([centre[0] + radius, centre[1]], origin));
        b.arc(
            rel(centre, origin),
            vector(radius as f32, radius as f32),
            Angle::radians(std::f32::consts::TAU),
            Angle::zero(),
        );
        b.close();
        self.path(out, &b.build(), s, 0.05);
    }
}

fn rel(p: [f64; 2], origin: [f64; 2]) -> Point {
    point((p[0] - origin[0]) as f32, (p[1] - origin[1]) as f32)
}

fn tile_key(p: [f64; 2]) -> (i64, i64) {
    (
        (p[0] / TILE_SIZE).floor() as i64,
        (p[1] / TILE_SIZE).floor() as i64,
    )
}

/// Bounds of a piece's centre lines.
pub fn piece_bounds(piece: &Piece) -> Aabb {
    let mut b = Aabb::EMPTY;
    for seg in &piece.segments {
        for p in seg.flatten(0.5) {
            b.add(p);
        }
    }
    b
}

/// Tessellates the whole layout; `polarity` draws rail A orange and rail B turquoise and dashed.
pub fn tessellate(layout: &Layout, polarity: bool) -> Vec<TileMesh> {
    let mut tiles: BTreeMap<(i64, i64), TileMesh> = BTreeMap::new();
    let mut stroker = Stroker {
        tess: StrokeTessellator::new(),
    };
    let piece_tiles: Vec<(i64, i64)> = layout
        .pieces
        .iter()
        .map(|piece| tile_key(piece_bounds(piece).centre()))
        .collect();

    for (piece, key) in layout.pieces.iter().zip(&piece_tiles) {
        let tile = tiles
            .entry(*key)
            .or_insert_with(|| TileMesh::new([key.0 as f64 * TILE_SIZE, key.1 as f64 * TILE_SIZE]));
        let origin = tile.origin;
        let colour = level_colour(piece.level);
        let centre = Style {
            half_width_mm: 0.0,
            min_half_px: 0.75,
            dash_px: 0.0,
            color: colour,
        };
        let rail = |c: u32, dash: f32| Style {
            half_width_mm: 0.5,
            min_half_px: 0.5,
            dash_px: dash,
            color: c,
        };
        let (rail_a, rail_b) = if polarity {
            (rail(POLARITY_A, 0.0), rail(POLARITY_B, 8.0))
        } else {
            (rail(colour, 0.0), rail(colour, 0.0))
        };
        for seg in &piece.segments {
            stroker.segment(&mut tile.centre, seg, origin, centre, 1.0);
            stroker.segment(
                &mut tile.rails,
                &seg.offset(GAUGE / 2.0),
                origin,
                rail_a,
                0.05,
            );
            stroker.segment(
                &mut tile.rails,
                &seg.offset(-GAUGE / 2.0),
                origin,
                rail_b,
                0.05,
            );
            add_sleepers(&mut tile.sleepers, seg, origin);
            for p in seg.flatten(0.5) {
                tile.bounds.add(p);
            }
        }
    }

    for object in &layout.objects {
        let key = piece_tiles[object.piece];
        let Some(tile) = tiles.get_mut(&key) else {
            continue;
        };
        let seg = layout.pieces[object.piece].segments[0];
        let origin = tile.origin;
        let symbol = |c: u32| Style {
            half_width_mm: 0.35,
            min_half_px: 0.6,
            dash_px: 0.0,
            color: c,
        };
        let mid = seg.pose_at(seg.length() * 0.5);
        match object.kind {
            ObjectKind::Signal => {
                let base = seg.pose_at(seg.length() * 0.15).shifted(-28.0);
                let top = base.advanced(12.0);
                let s = symbol(SIGNAL);
                stroker.polyline(&mut tile.symbols, &[base.point(), top.point()], origin, s);
                stroker.circle(&mut tile.symbols, top.advanced(4.0).point(), 4.0, origin, s);
            }
            ObjectKind::Feeder => {
                let on_rail = mid.shifted(-GAUGE / 2.0);
                let lead = mid.shifted(-GAUGE / 2.0 - 20.0);
                let s = symbol(POLARITY_A);
                stroker.polyline(
                    &mut tile.symbols,
                    &[on_rail.point(), lead.point()],
                    origin,
                    s,
                );
                let dot = Style {
                    half_width_mm: 1.5,
                    ..s
                };
                stroker.circle(&mut tile.symbols, on_rail.point(), 1.5, origin, dot);
            }
            ObjectKind::FeedbackSection => {
                bracket(
                    &mut stroker,
                    &mut tile.symbols,
                    &seg,
                    -24.0,
                    origin,
                    symbol(SECONDARY),
                );
            }
            ObjectKind::Block => {
                bracket(
                    &mut stroker,
                    &mut tile.symbols,
                    &seg,
                    30.0,
                    origin,
                    symbol(BLOCK),
                );
            }
        }
        tile.bounds.add(mid.shifted(-60.0).point());
        tile.bounds.add(mid.shifted(60.0).point());
    }

    for b in &layout.benchwork {
        let key = tile_key(b.centre());
        let tile = tiles
            .entry(key)
            .or_insert_with(|| TileMesh::new([key.0 as f64 * TILE_SIZE, key.1 as f64 * TILE_SIZE]));
        let s = Style {
            half_width_mm: 0.0,
            min_half_px: 0.5,
            dash_px: 0.0,
            color: SECONDARY,
        };
        let corners = [
            b.min,
            [b.max[0], b.min[1]],
            b.max,
            [b.min[0], b.max[1]],
            b.min,
        ];
        stroker.polyline(&mut tile.symbols, &corners, tile.origin, s);
        tile.bounds.union(b);
    }
    tiles.into_values().collect()
}

fn add_sleepers(out: &mut Vec<SleeperInstance>, seg: &Segment, origin: [f64; 2]) {
    let length = seg.length();
    let count = (length / SLEEPER_PITCH).floor().max(1.0) as usize;
    for i in 0..count {
        let pose: Pose = seg.pose_at((i as f64 + 0.5) * length / count as f64);
        let [dx, dy] = pose.dir();
        out.push(SleeperInstance {
            pos: [(pose.x - origin[0]) as f32, (pose.y - origin[1]) as f32],
            dir: [dx as f32, dy as f32],
            color: SLEEPER,
        });
    }
}

/// A bracket parallel to the track at `lateral`, with ticks towards it at both ends.
fn bracket(
    st: &mut Stroker,
    out: &mut Mesh,
    seg: &Segment,
    lateral: f64,
    origin: [f64; 2],
    s: Style,
) {
    let side = seg.offset(lateral);
    let tick = seg.offset(lateral - 6.0 * lateral.signum());
    let mut points = vec![tick.start().point()];
    points.extend(side.flatten(0.1));
    points.push(tick.end().point());
    st.polyline(out, &points, origin, s);
}
