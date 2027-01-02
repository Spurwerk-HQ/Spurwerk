// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The triangles of one piece of track.

use glam::DVec2;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Support;

use crate::bytes::Bytes;
use crate::line_mesh::LineMesh;
use crate::line_mesh::LineMesher;
use crate::line_mesh::LineStyle;
use crate::look::DrawnPiece;
use crate::look::Look;
use crate::room_left::RoomLeft;
use crate::room_left::Taken;
use crate::track_course::EDGE;
use crate::track_course::TrackCourse;

/// The width of a rail and the length and width of a sleeper as shares of the gauge.
const RAIL_WIDTH: f64 = 0.05;
const SLEEPER_LENGTH: f64 = 1.8;
const SLEEPER_WIDTH: f64 = 0.17;
/// The width of the edge of a bridge as a share of the gauge.
const BRIDGE_EDGE_WIDTH: f64 = 0.12;
/// How much wider the edge of a bridge is on the screen than that of a roadbed, at least.
const BRIDGE_EDGE: f32 = 2.0;
/// The bytes of a sleeper: its middle, half its length as a vector, half its width, its colour.
pub(crate) const SLEEPER_BYTES: u64 = 24;

/// A piece as the graphics device draws it, relative to the origin of its tile.
#[derive(Clone, Debug, Default)]
pub(crate) struct PieceMesh {
    pub(crate) centre_lines: LineMesh,
    pub(crate) rails: LineMesh,
    pub(crate) sleepers: Bytes,
    pub(crate) sleeper_count: u32,
    /// How many of the points of the plan it takes.
    pub(crate) points: Taken,
}

impl PieceMesh {
    /// The triangles of `drawn` relative to `origin`, as fine as `left` allows.
    pub(crate) fn new(origin: DVec2, drawn: &DrawnPiece, look: &Look, left: &mut RoomLeft) -> Self {
        let mut centre_lines = LineMesher::new(origin);
        let mut rails = LineMesher::new(origin);
        let mut sleepers = Bytes::default();
        let mut sleeper_count = 0;
        let mut points = Taken::default();
        let bed = drawn.piece.bed;
        let centre_line = LineStyle {
            half_width: 0.0,
            least_half_width: look.centre_line / 2.0,
            colour: drawn.colour,
        };
        let gauge = drawn.gauge.map(Length::millimetres);
        // Track without a gauge is a line at every zoom.
        let rail = gauge.map_or(centre_line, |gauge| LineStyle {
            half_width: narrow(gauge * RAIL_WIDTH / 2.0),
            least_half_width: look.rail / 2.0,
            colour: drawn.colour,
        });
        let edge = gauge.and_then(|gauge| edge(bed.support, gauge, drawn, look));
        for curve in drawn.piece.curves() {
            let (course, taken) = TrackCourse::within(left, &curve, gauge, bed);
            points.add(taken);
            for line in &course.centre {
                centre_lines.add(line, centre_line);
            }
            for line in &course.rails {
                rails.add(line, rail);
            }
            for line in &course.edges {
                if let Some(edge) = edge {
                    rails.add(line, edge);
                }
            }
            let gauge = gauge.unwrap_or_default();
            for pose in course.sleepers {
                sleepers.push_point(pose.position - origin);
                sleepers.push_point(pose.left() * (gauge * SLEEPER_LENGTH / 2.0));
                sleepers.push(narrow(gauge * SLEEPER_WIDTH / 2.0));
                sleepers.push_colour(look.sleepers);
                sleeper_count += 1;
            }
        }
        Self {
            centre_lines: centre_lines.finish(),
            rails: rails.finish(),
            sleepers,
            sleeper_count,
            points,
        }
    }

    /// The size of its largest buffer in bytes.
    pub(crate) fn largest_buffer(&self) -> usize {
        let lines = [&self.centre_lines, &self.rails];
        let lines = lines.map(|lines| lines.vertices.len().max(lines.index_bytes()));
        lines.into_iter().fold(self.sleepers.len(), usize::max)
    }

    /// Adds the triangles of a piece with the same origin.
    pub(crate) fn append(&mut self, other: &Self) {
        self.centre_lines.append(&other.centre_lines);
        self.rails.append(&other.rails);
        self.sleepers.append(&other.sleepers);
        self.sleeper_count += other.sleeper_count;
        self.points.add(other.points);
    }
}

/// Half the width of track with everything beside its rails, in millimetres.
pub(crate) fn half_width(gauge: f64, support: Support) -> f64 {
    match support {
        Support::Ground => gauge * SLEEPER_LENGTH / 2.0,
        Support::Roadbed | Support::Bridge => gauge * EDGE,
    }
}

/// How the edges of what track of `gauge` lies on look, if it has any.
fn edge(support: Support, gauge: f64, drawn: &DrawnPiece, look: &Look) -> Option<LineStyle> {
    match support {
        Support::Ground => None,
        Support::Roadbed => Some(LineStyle {
            half_width: 0.0,
            least_half_width: look.rail / 2.0,
            colour: look.sleepers,
        }),
        Support::Bridge => Some(LineStyle {
            half_width: narrow(gauge * BRIDGE_EDGE_WIDTH / 2.0),
            least_half_width: look.rail * BRIDGE_EDGE / 2.0,
            colour: drawn.colour,
        }),
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Widths on the graphics device need no more than single precision."
)]
const fn narrow(value: f64) -> f32 {
    value as f32
}
