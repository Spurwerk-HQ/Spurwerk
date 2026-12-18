// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The synthetic layout: H0 track in cells of ovals and yards on stacked levels, with the object
//! counts of assumption A3 (03).

use std::f64::consts::PI;

use crate::geom::{Aabb, Pose, Segment};

/// H0 track gauge.
pub const GAUGE: f64 = 16.5;
const CELL_W: f64 = 2400.0;
const CELL_H: f64 = 1200.0;
const COLS: usize = 5;
const ROWS: usize = 6;
/// Cells of one level; cell `i` lies on level `i / CELLS_PER_LEVEL`.
pub const CELLS_PER_LEVEL: usize = COLS * ROWS;
/// Offset of each further level, so that stacked levels do not coincide.
const LEVEL_SHIFT: [f64; 2] = [150.0, 90.0];
const STRAIGHT: f64 = 220.0;
const YARD_STRAIGHT: f64 = 230.0;
const TURNOUT_LENGTH: f64 = 230.0;
const TURNOUT_RADIUS: f64 = 870.0;
const TURNOUT_ANGLE: f64 = 15.0 * PI / 180.0;
const OVAL_RADII: [f64; 3] = [360.0, 420.0, 480.0];
const YARD_TRACKS: usize = 8;

/// Object counts of a large layout (03 A3).
pub const SIGNALS: usize = 200;
pub const FEEDERS: usize = 300;
pub const FEEDBACK_SECTIONS: usize = 300;
pub const BLOCKS: usize = 150;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PieceKind {
    Straight,
    Curve,
    Turnout,
}

pub struct Piece {
    pub kind: PieceKind,
    pub segments: Vec<Segment>,
    pub level: usize,
    pub name: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObjectKind {
    Signal,
    Feeder,
    FeedbackSection,
    Block,
}

/// A layout object attached to a track piece.
pub struct PlanObject {
    pub kind: ObjectKind,
    pub piece: usize,
    pub name: String,
}

pub struct Layout {
    pub pieces: Vec<Piece>,
    pub objects: Vec<PlanObject>,
    /// Benchwork outlines, one per cell.
    pub benchwork: Vec<Aabb>,
    pub levels: usize,
    pub extent: Aabb,
}

impl Layout {
    pub fn turnouts(&self) -> usize {
        self.pieces
            .iter()
            .filter(|p| p.kind == PieceKind::Turnout)
            .count()
    }
}

/// Builds a layout with exactly `piece_count` track pieces.
pub fn generate(piece_count: usize) -> Layout {
    let mut segments: Vec<(PieceKind, Vec<Segment>, usize)> = Vec::new();
    let mut benchwork = Vec::new();
    let mut cell = 0;
    while segments.len() < piece_count {
        let level = cell / CELLS_PER_LEVEL;
        let origin = cell_origin(cell);
        let cell_pieces = if is_yard(cell) {
            yard_cell(origin)
        } else {
            oval_cell(origin)
        };
        segments.extend(cell_pieces.into_iter().map(|(k, s)| (k, s, level)));
        benchwork.push(Aabb {
            min: [origin[0] + 20.0, origin[1] + 20.0],
            max: [origin[0] + CELL_W - 20.0, origin[1] + CELL_H - 20.0],
        });
        cell += 1;
    }
    segments.truncate(piece_count);
    let levels = cell.div_ceil(CELLS_PER_LEVEL);

    let mut counters = [0usize; 3];
    let pieces: Vec<Piece> = segments
        .into_iter()
        .map(|(kind, segments, level)| {
            let (slot, prefix) = match kind {
                PieceKind::Straight => (0, "G"),
                PieceKind::Curve => (1, "R"),
                PieceKind::Turnout => (2, "W"),
            };
            counters[slot] += 1;
            Piece {
                kind,
                segments,
                level,
                name: format!("{prefix}{}", counters[slot]),
            }
        })
        .collect();

    let mut extent = Aabb::EMPTY;
    for b in &benchwork {
        extent.union(b);
    }
    let objects = objects(pieces.len());
    Layout {
        pieces,
        objects,
        benchwork,
        levels,
        extent,
    }
}

/// Lower-left corner of a cell; cells fill a level row by row, then the next level.
pub fn cell_origin(cell: usize) -> [f64; 2] {
    let level = cell / CELLS_PER_LEVEL;
    let in_level = cell % CELLS_PER_LEVEL;
    [
        (in_level % COLS) as f64 * CELL_W + level as f64 * LEVEL_SHIFT[0],
        (in_level / COLS) as f64 * CELL_H + level as f64 * LEVEL_SHIFT[1],
    ]
}

/// Every third cell holds a yard, the others ovals.
pub fn is_yard(cell: usize) -> bool {
    cell % 3 == 2
}

/// Centre of the ladder of the first yard, where the script zooms in.
pub fn yard_focus() -> [f64; 2] {
    let origin = cell_origin(2);
    [origin[0] + 700.0, origin[1] + 420.0]
}

/// Centre of the first oval cell.
pub fn oval_focus() -> [f64; 2] {
    let origin = cell_origin(0);
    [origin[0] + CELL_W / 2.0, origin[1] + CELL_H / 2.0]
}

/// Three concentric ovals and two turnouts between the inner two.
fn oval_cell(origin: [f64; 2]) -> Vec<(PieceKind, Vec<Segment>)> {
    let centre = [origin[0] + CELL_W / 2.0, origin[1] + CELL_H / 2.0];
    let straights = 6;
    let half = STRAIGHT * straights as f64 / 2.0;
    let mut out = Vec::new();
    for radius in OVAL_RADII {
        let mut pose = Pose::new(centre[0] - half, centre[1] - radius, 0.0);
        for _ in 0..2 {
            for _ in 0..straights {
                let seg = Segment::Line {
                    start: pose,
                    length: STRAIGHT,
                };
                pose = seg.end();
                out.push((PieceKind::Straight, vec![seg]));
            }
            for _ in 0..6 {
                let seg = Segment::Arc {
                    start: pose,
                    radius,
                    sweep: PI / 6.0,
                };
                pose = seg.end();
                out.push((PieceKind::Curve, vec![seg]));
            }
        }
    }
    let outer = Pose::new(centre[0] - 400.0, centre[1] - OVAL_RADII[1], 0.0);
    let inner = Pose::new(centre[0] + 400.0, centre[1] - OVAL_RADII[0], PI);
    out.push((PieceKind::Turnout, turnout(outer, 1.0)));
    out.push((PieceKind::Turnout, turnout(inner, 1.0)));
    out
}

/// A yard ladder of turnouts at 15° with its parallel tracks, and a through track above.
fn yard_cell(origin: [f64; 2]) -> Vec<(PieceKind, Vec<Segment>)> {
    let mut out = Vec::new();
    let ladder = Pose::new(origin[0] + 100.0, origin[1] + 150.0, TURNOUT_ANGLE);
    let end_x = origin[0] + CELL_W - 100.0;
    for i in 0..YARD_TRACKS {
        let start = ladder.advanced(i as f64 * TURNOUT_LENGTH);
        let segs = turnout(start, -1.0);
        let mut pose = segs[1].end();
        out.push((PieceKind::Turnout, segs));
        while pose.x + YARD_STRAIGHT <= end_x {
            let seg = Segment::Line {
                start: pose,
                length: YARD_STRAIGHT,
            };
            pose = seg.end();
            out.push((PieceKind::Straight, vec![seg]));
        }
    }
    let mut pose = Pose::new(origin[0] + 100.0, origin[1] + CELL_H - 250.0, 0.0);
    while pose.x + YARD_STRAIGHT <= end_x {
        let seg = Segment::Line {
            start: pose,
            length: YARD_STRAIGHT,
        };
        pose = seg.end();
        out.push((PieceKind::Straight, vec![seg]));
    }
    out
}

/// A turnout's straight and diverging routes; `side` is 1 for left and -1 for right.
fn turnout(start: Pose, side: f64) -> Vec<Segment> {
    vec![
        Segment::Line {
            start,
            length: TURNOUT_LENGTH,
        },
        Segment::Arc {
            start,
            radius: TURNOUT_RADIUS,
            sweep: TURNOUT_ANGLE * side,
        },
    ]
}

/// Signals, feeders, feedback sections and blocks spread over the pieces by prime strides.
fn objects(piece_count: usize) -> Vec<PlanObject> {
    let groups = [
        (ObjectKind::Signal, SIGNALS, 7_919, "S"),
        (ObjectKind::Feeder, FEEDERS, 104_729, "F"),
        (
            ObjectKind::FeedbackSection,
            FEEDBACK_SECTIONS,
            15_485_863,
            "M",
        ),
        (ObjectKind::Block, BLOCKS, 32_452_843, "B"),
    ];
    let mut out = Vec::new();
    for (kind, count, stride, prefix) in groups {
        for k in 0..count {
            out.push(PlanObject {
                kind,
                piece: (k * stride + 13) % piece_count.max(1),
                name: format!("{prefix}{}", k + 1),
            });
        }
    }
    out
}
