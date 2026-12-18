// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The scripted pan and zoom of R-NF-1: a fixed number of frames per phase, so every run draws
//! the same views whatever its frame rate.

use crate::geom::Aabb;
use crate::layout::{oval_focus, yard_focus};
use crate::view::Camera;

/// One phase: the camera moves from the previous target to this one over `frames` frames.
pub struct Phase {
    pub name: &'static str,
    pub frames: u32,
    pub target: Camera,
}

/// The zoom at which the whole layout fits into a canvas of `canvas` dip.
pub fn fit(extent: &Aabb, canvas: [f64; 2]) -> Camera {
    let w = extent.max[0] - extent.min[0];
    let h = extent.max[1] - extent.min[1];
    Camera {
        centre: extent.centre(),
        scale: (canvas[0] / w).min(canvas[1] / h) * 0.95,
    }
}

/// Builds the script for a layout of `extent` in a canvas of `canvas` dip.
pub fn phases(extent: &Aabb, canvas: [f64; 2]) -> Vec<Phase> {
    let whole = fit(extent, canvas);
    let at = |fx: f64, fy: f64| {
        [
            extent.min[0] + fx * (extent.max[0] - extent.min[0]),
            extent.min[1] + fy * (extent.max[1] - extent.min[1]),
        ]
    };
    let cam = |centre: [f64; 2], scale: f64| Camera { centre, scale };
    let yard = yard_focus();
    let oval = oval_focus();
    let mut out = vec![
        Phase {
            name: "fit-pan",
            frames: 240,
            target: cam(at(0.4, 0.45), whole.scale * 1.3),
        },
        Phase {
            name: "zoom-in-close",
            frames: 360,
            target: cam(yard, 4.0),
        },
        Phase {
            name: "pan-close",
            frames: 480,
            target: cam([yard[0] + 1400.0, yard[1]], 4.0),
        },
        Phase {
            name: "zoom-out-mid",
            frames: 300,
            target: cam(at(0.5, 0.35), 0.6),
        },
        Phase {
            name: "pan-mid",
            frames: 600,
            target: cam(at(0.85, 0.8), 0.6),
        },
        Phase {
            name: "zoom-detail",
            frames: 240,
            target: cam(oval, 1.5),
        },
        Phase {
            name: "pan-detail",
            frames: 360,
            target: cam([oval[0] + 4800.0, oval[1] + 1200.0], 1.5),
        },
        Phase {
            name: "zoom-out-fit",
            frames: 300,
            target: whole,
        },
    ];
    for i in 0..3 {
        let focus = at(0.2 + 0.3 * i as f64, 0.5);
        out.push(Phase {
            name: "zoom-burst",
            frames: 60,
            target: cam(focus, 2.0),
        });
        out.push(Phase {
            name: "zoom-burst",
            frames: 60,
            target: whole,
        });
    }
    out
}

/// The name of the phase whose last frame is `frame`.
pub fn phase_end(phases: &[Phase], frame: u32) -> Option<&'static str> {
    let mut end = 0;
    for p in phases {
        end += p.frames;
        if frame + 1 == end {
            return Some(p.name);
        }
    }
    None
}

pub fn total_frames(phases: &[Phase]) -> u32 {
    phases.iter().map(|p| p.frames).sum()
}

/// Camera and phase name at `frame`, starting from `start`; `None` after the last phase.
pub fn camera_at(phases: &[Phase], start: Camera, frame: u32) -> Option<(Camera, &'static str)> {
    let mut from = start;
    let mut first = 0;
    for p in phases {
        if frame < first + p.frames {
            let t = f64::from(frame - first + 1) / f64::from(p.frames);
            let e = t * t * (3.0 - 2.0 * t);
            let lerp = |a: f64, b: f64| a + (b - a) * e;
            let scale = (from.scale.ln() + (p.target.scale.ln() - from.scale.ln()) * e).exp();
            let cam = Camera {
                centre: [
                    lerp(from.centre[0], p.target.centre[0]),
                    lerp(from.centre[1], p.target.centre[1]),
                ],
                scale,
            };
            return Some((cam, p.name));
        }
        first += p.frames;
        from = p.target;
    }
    None
}
