// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The triangles of one piece of track.

use std::iter;

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Cover;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;

use crate::bytes::Bytes;
use crate::detail::SLEEPER_PITCH;
use crate::line_mesh::LineMesh;
use crate::line_mesh::LineMesher;
use crate::line_mesh::LineStyle;
use crate::look::DrawnPiece;
use crate::look::Look;
use crate::track_dashes::track_dashes;

/// How far the drawn lines may leave the curves, in millimetres.
const CENTRE_LINE_TOLERANCE: f64 = 0.5;
const RAIL_TOLERANCE: f64 = 0.02;
/// The width of a rail and the length and width of a sleeper as shares of the gauge.
const RAIL_WIDTH: f64 = 0.05;
const SLEEPER_LENGTH: f64 = 1.8;
const SLEEPER_WIDTH: f64 = 0.17;
/// The distance of the edges of a roadbed or a bridge from the middle of the track, the width of
/// the edge of a bridge, and a dash of hidden track with the gap after it, as shares of the gauge.
const EDGE: f64 = 1.1;
const BRIDGE_EDGE_WIDTH: f64 = 0.12;
const RAIL_DASH: f64 = 1.5;
const CENTRE_LINE_DASH: f64 = 6.0;
/// The gauge that the dashes of track of an unknown gauge go by, in millimetres.
const USUAL_GAUGE: f64 = 10.0;
/// How much wider the edge of a bridge is on the screen than that of a roadbed, at least.
const BRIDGE_EDGE: f32 = 2.0;
/// The most parts that one curve is drawn with.
const MOST_PARTS: f64 = 4_096.0;
/// The bytes of a sleeper: its middle, half its length as a vector, half its width, its colour.
pub(crate) const SLEEPER_BYTES: u64 = 24;

/// A piece as the graphics device draws it, relative to the origin of its tile.
#[derive(Clone, Debug, Default)]
pub(crate) struct PieceMesh {
    pub(crate) centre_lines: LineMesh,
    pub(crate) rails: LineMesh,
    pub(crate) sleepers: Bytes,
    pub(crate) sleeper_count: u32,
}

impl PieceMesh {
    /// The triangles of `drawn` relative to `origin`.
    pub(crate) fn new(origin: DVec2, drawn: &DrawnPiece, look: &Look) -> Self {
        let mut centre_lines = LineMesher::new(origin);
        let mut rails = LineMesher::new(origin);
        let mut sleepers = Bytes::default();
        let mut sleeper_count = 0;
        let bed = drawn.piece.bed;
        let centre_line = LineStyle {
            half_width: 0.0,
            least_half_width: look.centre_line / 2.0,
            colour: drawn.colour,
        };
        let tolerance = Length::from_millimetres(CENTRE_LINE_TOLERANCE);
        let gauge = drawn.gauge.map(Length::millimetres);
        let centre_line_dash = gauge.unwrap_or(USUAL_GAUGE) * CENTRE_LINE_DASH;
        for curve in drawn.piece.curves() {
            let points = curve.polyline(tolerance);
            add_track(
                &mut centre_lines,
                &points,
                centre_line,
                bed.cover,
                centre_line_dash,
            );
            let Some(gauge) = gauge else {
                // Track without a gauge is a line at every zoom.
                add_track(
                    &mut rails,
                    &points,
                    centre_line,
                    bed.cover,
                    centre_line_dash,
                );
                continue;
            };
            let rail = LineStyle {
                half_width: narrow(gauge * RAIL_WIDTH / 2.0),
                least_half_width: look.rail / 2.0,
                colour: drawn.colour,
            };
            let poses = poses_along(&curve, gauge);
            let beside = |side| {
                let side = Length::from_millimetres(side);
                let points = poses.iter().map(|pose| pose.shifted(side).position);
                points.collect::<Vec<_>>()
            };
            for side in [gauge / 2.0, -gauge / 2.0] {
                add_track(
                    &mut rails,
                    &beside(side),
                    rail,
                    bed.cover,
                    gauge * RAIL_DASH,
                );
            }
            if let Some(edge) = edge(bed.support, gauge, drawn, look) {
                for side in [gauge * EDGE, -gauge * EDGE] {
                    rails.add(&beside(side), edge);
                }
            }
            if bed.sleepers == Sleepers::Covered || bed.cover == Cover::Hidden {
                continue;
            }
            for pose in sleepers_along(&curve, gauge) {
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
        }
    }

    /// Adds the triangles of a piece with the same origin.
    pub(crate) fn append(&mut self, other: &Self) {
        self.centre_lines.append(&other.centre_lines);
        self.rails.append(&other.rails);
        self.sleepers.append(&other.sleepers);
        self.sleeper_count += other.sleeper_count;
    }
}

/// Half the width of track with everything beside its rails, in millimetres.
pub(crate) fn half_width(gauge: f64, support: Support) -> f64 {
    match support {
        Support::Ground => gauge * SLEEPER_LENGTH / 2.0,
        Support::Roadbed | Support::Bridge => gauge * EDGE,
    }
}

/// Adds a line of track, in dashes if the track is hidden.
fn add_track(lines: &mut LineMesher, points: &[DVec2], style: LineStyle, cover: Cover, dash: f64) {
    match cover {
        Cover::Open => lines.add(points, style),
        Cover::Hidden => {
            for dash in track_dashes(points, dash) {
                lines.add(&dash, style);
            }
        }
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

/// Poses along `curve` that are close enough for both rails to look round.
fn poses_along(curve: &Curve, gauge: f64) -> Vec<Pose> {
    let bend = curve.tightest().radians_per_millimetre().abs();
    let length = curve.length().millimetres();
    // A chord of an arc of radius r with the height h is as long as √(8rh).
    let radius = bend.recip() + gauge / 2.0;
    let chord = (8.0 * radius * RAIL_TOLERANCE).sqrt();
    let angle = chord / radius;
    let parts = (length * bend / angle).ceil();
    let parts = if parts.is_finite() { parts } else { 1.0 };
    evenly(curve, parts.clamp(1.0, MOST_PARTS), 0.0)
}

/// The middles of the sleepers of `curve`.
fn sleepers_along(curve: &Curve, gauge: f64) -> Vec<Pose> {
    let count = (curve.length().millimetres() / (gauge * SLEEPER_PITCH)).round();
    let count = count.clamp(1.0, MOST_PARTS);
    let mut middles = evenly(curve, count, 0.5);
    middles.pop();
    middles
}

/// The poses at the ends of `parts` equal parts, moved on by `share` of a part.
fn evenly(curve: &Curve, parts: f64, share: f64) -> Vec<Pose> {
    let step = curve.length().millimetres() / parts;
    iter::successors(Some(share), |place| Some(place + 1.0))
        .take_while(|place| *place <= parts + share)
        .map(|place| curve.pose_at(Length::from_millimetres(place * step)))
        .collect()
}
