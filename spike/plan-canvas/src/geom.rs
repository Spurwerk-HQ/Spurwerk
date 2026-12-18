// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Track geometry in millimetres; x points right, y points up, headings are radians from +x.

/// A position with a heading along the track.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
}

impl Pose {
    pub fn new(x: f64, y: f64, heading: f64) -> Self {
        Self { x, y, heading }
    }

    /// Unit vector to the left of the heading.
    pub fn left(&self) -> [f64; 2] {
        [-self.heading.sin(), self.heading.cos()]
    }

    /// Unit vector along the heading.
    pub fn dir(&self) -> [f64; 2] {
        [self.heading.cos(), self.heading.sin()]
    }

    /// The pose `distance` further along a straight line.
    pub fn advanced(&self, distance: f64) -> Self {
        let [dx, dy] = self.dir();
        Self::new(self.x + dx * distance, self.y + dy * distance, self.heading)
    }

    /// The pose moved sideways; positive is to the left.
    pub fn shifted(&self, lateral: f64) -> Self {
        let [lx, ly] = self.left();
        Self::new(self.x + lx * lateral, self.y + ly * lateral, self.heading)
    }

    pub fn point(&self) -> [f64; 2] {
        [self.x, self.y]
    }
}

/// One centre-line element of a track piece.
#[derive(Clone, Copy, Debug)]
pub enum Segment {
    Line {
        start: Pose,
        length: f64,
    },
    /// A positive sweep turns left (counter-clockwise).
    Arc {
        start: Pose,
        radius: f64,
        sweep: f64,
    },
}

impl Segment {
    pub fn start(&self) -> Pose {
        match *self {
            Segment::Line { start, .. } | Segment::Arc { start, .. } => start,
        }
    }

    pub fn length(&self) -> f64 {
        match *self {
            Segment::Line { length, .. } => length,
            Segment::Arc { radius, sweep, .. } => radius * sweep.abs(),
        }
    }

    /// Centre of an arc.
    pub fn centre(&self) -> Option<[f64; 2]> {
        match *self {
            Segment::Line { .. } => None,
            Segment::Arc {
                start,
                radius,
                sweep,
            } => {
                let [lx, ly] = start.left();
                let turn = sweep.signum();
                Some([start.x + lx * radius * turn, start.y + ly * radius * turn])
            }
        }
    }

    /// The pose at arc length `s` from the start.
    pub fn pose_at(&self, s: f64) -> Pose {
        match *self {
            Segment::Line { start, .. } => start.advanced(s),
            Segment::Arc {
                start,
                radius,
                sweep,
            } => {
                let turn = sweep.signum();
                let [cx, cy] = self.centre().unwrap_or(start.point());
                let heading = start.heading + s / radius * turn;
                let left = [-heading.sin(), heading.cos()];
                Pose::new(
                    cx - left[0] * radius * turn,
                    cy - left[1] * radius * turn,
                    heading,
                )
            }
        }
    }

    pub fn end(&self) -> Pose {
        self.pose_at(self.length())
    }

    /// The parallel segment `lateral` millimetres to the left.
    pub fn offset(&self, lateral: f64) -> Segment {
        match *self {
            Segment::Line { start, length } => Segment::Line {
                start: start.shifted(lateral),
                length,
            },
            Segment::Arc {
                start,
                radius,
                sweep,
            } => Segment::Arc {
                start: start.shifted(lateral),
                radius: radius - lateral * sweep.signum(),
                sweep,
            },
        }
    }

    /// Points along the segment whose chords deviate at most `tolerance` from it.
    pub fn flatten(&self, tolerance: f64) -> Vec<[f64; 2]> {
        let steps = match *self {
            Segment::Line { .. } => 1,
            Segment::Arc { radius, sweep, .. } => {
                let step = 2.0 * (1.0 - tolerance / radius).clamp(-1.0, 1.0).acos();
                (sweep.abs() / step.max(1e-6)).ceil().max(1.0) as usize
            }
        };
        let length = self.length();
        (0..=steps)
            .map(|i| self.pose_at(length * i as f64 / steps as f64).point())
            .collect()
    }
}

/// Axis-aligned box in millimetres.
#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Aabb {
    pub const EMPTY: Self = Self {
        min: [f64::INFINITY, f64::INFINITY],
        max: [f64::NEG_INFINITY, f64::NEG_INFINITY],
    };

    pub fn add(&mut self, p: [f64; 2]) {
        self.min = [self.min[0].min(p[0]), self.min[1].min(p[1])];
        self.max = [self.max[0].max(p[0]), self.max[1].max(p[1])];
    }

    pub fn union(&mut self, other: &Aabb) {
        self.add(other.min);
        self.add(other.max);
    }

    pub fn grown(&self, margin: f64) -> Self {
        Self {
            min: [self.min[0] - margin, self.min[1] - margin],
            max: [self.max[0] + margin, self.max[1] + margin],
        }
    }

    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min[0] <= other.max[0]
            && other.min[0] <= self.max[0]
            && self.min[1] <= other.max[1]
            && other.min[1] <= self.max[1]
    }

    pub fn centre(&self) -> [f64; 2] {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
        ]
    }
}

/// Distance from `p` to the polyline `points`.
pub fn distance_to_polyline(p: [f64; 2], points: &[[f64; 2]]) -> f64 {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let ab = [b[0] - a[0], b[1] - a[1]];
            let ap = [p[0] - a[0], p[1] - a[1]];
            let len2 = ab[0] * ab[0] + ab[1] * ab[1];
            let t = if len2 > 0.0 {
                ((ap[0] * ab[0] + ap[1] * ab[1]) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = [ap[0] - ab[0] * t, ap[1] - ab[1] * t];
            (d[0] * d[0] + d[1] * d[1]).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
}
