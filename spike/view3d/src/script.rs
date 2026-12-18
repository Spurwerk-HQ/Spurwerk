// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scripted camera of R-SCN-1's orbit, fly and walk: a fixed number of frames per phase, so
//! that every run draws the same views whatever its frame rate.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::camera::{Camera, Orbit};
use crate::geom::Aabb;
use crate::layout::{CELLS_PER_LEVEL, Layout, PieceKind, is_yard};
use crate::math::{self, Vec3};
use crate::scene::{level_base, rail_top};

struct Phase {
    name: &'static str,
    frames: u32,
}

const PHASES: [Phase; 3] = [
    Phase {
        name: "orbit",
        frames: 900,
    },
    Phase {
        name: "fly",
        frames: 900,
    },
    Phase {
        name: "walk",
        frames: 900,
    },
];

/// The level the flight and the walk use: open to the sky where the third level ends.
const LEVEL: usize = 1;
/// Orbit: radius relative to the layout's larger side, and eye height above the floor.
const ORBIT_RADIUS: f32 = 0.75;
const ORBIT_EYE_MM: f32 = 3600.0;
/// Flight: height above the rails and how far ahead and below it looks.
const FLY_HEIGHT_MM: f32 = 250.0;
const FLY_AHEAD_MM: f32 = 800.0;
const FLY_DROP_MM: f32 = 260.0;
/// Eye height of an H0 figure, 1.7 m at 1:87, and its distance beside the track.
const FIGURE_EYE_MM: f32 = 19.5;
const FIGURE_SIDE_MM: f32 = 55.0;
/// The walker looks around by this much, this many times per walk.
const LOOK_AROUND: f32 = 50.0 * std::f32::consts::PI / 180.0;
const LOOK_SWINGS: f32 = 1.5;
/// The walker looks at a point this far ahead and this far below the eye.
const LOOK_DISTANCE_MM: f32 = 400.0;
const LOOK_DROP_MM: f32 = 12.0;

pub struct Script {
    centre: Vec3,
    radius: f32,
    fly: [Vec3; 2],
    walk: [Vec3; 2],
}

/// Start and end of the topmost straight track in the first yard cell of `LEVEL` whose board
/// lies beyond `open_from_y`, where no level above covers it.
fn yard_track(layout: &Layout, open_from_y: f64) -> Option<[[f64; 2]; 2]> {
    let first = LEVEL * CELLS_PER_LEVEL;
    let cell = (first..(first + CELLS_PER_LEVEL).min(layout.benchwork.len()))
        .find(|&c| is_yard(c) && layout.benchwork[c].min[1] >= open_from_y)?;
    let board = layout.benchwork[cell];
    let inside = |p: [f64; 2]| {
        p[0] >= board.min[0] && p[0] <= board.max[0] && p[1] >= board.min[1] && p[1] <= board.max[1]
    };
    let straights: Vec<_> = layout
        .pieces
        .iter()
        .filter(|p| p.level == LEVEL && p.kind == PieceKind::Straight)
        .map(|p| p.segments[0])
        .filter(|s| inside(s.start().point()) && s.start().heading.abs() < 1e-9)
        .collect();
    let top = straights
        .iter()
        .map(|s| s.start().y)
        .fold(f64::MIN, f64::max);
    let line: Vec<_> = straights.iter().filter(|s| s.start().y == top).collect();
    let from = line.iter().map(|s| s.start().x).fold(f64::MAX, f64::min);
    let to = line.iter().map(|s| s.end().x).fold(f64::MIN, f64::max);
    (from < to).then_some([[from, top], [to, top]])
}

impl Script {
    pub fn new(layout: &Layout) -> Self {
        let e: &Aabb = &layout.extent;
        let (w, d) = (e.max[0] - e.min[0], e.max[1] - e.min[1]);
        let at = |fx: f64, fy: f64| [e.min[0] + fx * w, e.min[1] + fy * d];
        let level_z = rail_top(LEVEL) as f32;
        let centre = e.centre();
        let fly_z = level_z + FLY_HEIGHT_MM;
        let [a, b] = [at(0.05, 0.45), at(0.95, 0.93)];
        let walk_z = level_base(LEVEL) as f32 + FIGURE_EYE_MM;
        let walk = yard_track(layout, e.min[1] + 0.45 * d).unwrap_or([at(0.4, 0.6), at(0.6, 0.6)]);
        let point = |p: [f64; 2], dy: f32, z: f32| [p[0] as f32, p[1] as f32 + dy, z];
        Self {
            centre: [centre[0] as f32, centre[1] as f32, level_z],
            radius: ORBIT_RADIUS * w.max(d) as f32,
            fly: [point(a, 0.0, fly_z), point(b, 0.0, fly_z)],
            walk: [
                point(walk[0], FIGURE_SIDE_MM, walk_z),
                point(walk[1], FIGURE_SIDE_MM, walk_z),
            ],
        }
    }

    /// The interactive camera at the start of the orbit.
    pub fn start_orbit(&self) -> Orbit {
        let rise = ORBIT_EYE_MM - self.centre[2];
        Orbit {
            target: self.centre,
            yaw: -FRAC_PI_2,
            pitch: rise.atan2(self.radius),
            distance: rise.hypot(self.radius),
        }
    }

    pub fn total_frames() -> u32 {
        PHASES.iter().map(|p| p.frames).sum()
    }

    /// The camera at `frame` and the name of its phase, or `None` after the last frame.
    pub fn at(&self, frame: u32) -> Option<(Camera, &'static str)> {
        let mut start = 0;
        for (i, phase) in PHASES.iter().enumerate() {
            if frame < start + phase.frames {
                let t = (frame - start) as f32 / phase.frames as f32;
                let camera = match i {
                    0 => self.orbit(t),
                    1 => self.flight(t),
                    _ => self.walk(t),
                };
                return Some((camera, phase.name));
            }
            start += phase.frames;
        }
        None
    }

    /// The phase whose middle is `frame`, for a screenshot.
    pub fn middle_of(frame: u32) -> Option<&'static str> {
        let mut start = 0;
        for phase in &PHASES {
            if frame == start + phase.frames / 2 {
                return Some(phase.name);
            }
            start += phase.frames;
        }
        None
    }

    fn orbit(&self, t: f32) -> Camera {
        let a = TAU * t - FRAC_PI_2;
        Camera {
            eye: [
                self.centre[0] + self.radius * a.cos(),
                self.centre[1] + self.radius * a.sin(),
                ORBIT_EYE_MM,
            ],
            target: self.centre,
        }
    }

    fn flight(&self, t: f32) -> Camera {
        let [from, to] = self.fly;
        let eye = math::add(from, math::scale(math::sub(to, from), t));
        let ahead = math::scale(math::normalize(math::sub(to, from)), FLY_AHEAD_MM);
        Camera {
            eye,
            target: math::add(math::add(eye, ahead), [0.0, 0.0, -FLY_DROP_MM]),
        }
    }

    fn walk(&self, t: f32) -> Camera {
        let [from, to] = self.walk;
        let eye = math::add(from, math::scale(math::sub(to, from), t));
        let yaw = LOOK_AROUND * (TAU * LOOK_SWINGS * t).sin();
        Camera {
            eye,
            target: math::add(
                eye,
                [
                    yaw.cos() * LOOK_DISTANCE_MM,
                    yaw.sin() * LOOK_DISTANCE_MM,
                    -LOOK_DROP_MM,
                ],
            ),
        }
    }
}
