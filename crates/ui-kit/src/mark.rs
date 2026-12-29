// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
// SPDX-FileCopyrightText: The Spurwerk contributors
// SPDX-FileCopyrightText: 2020-2026 Paweł Kuna

//! The small marks that components draw on the icons' grid of 24 units (design system 09 §2).

use std::f32::consts::TAU;

use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::Vec2;
use eframe::egui::emath::Rot2;
use eframe::egui::pos2;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;
use crate::svg_outline;

pub(crate) const GRID: f32 = 24.0;
/// Half the angle of the gap at the top of the power symbol, in radians.
const POWER_GAP: f32 = 0.7;
/// The straight parts that make up the circle of the power symbol.
const POWER_STEPS: u8 = 32;

/// A mark with a meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// The option is on.
    Check,
    /// The choice is taken.
    Radio,
    /// A list opens below.
    Expand,
    /// Something is wrong.
    Error,
    /// Something may be wrong.
    Warning,
    /// Something is worth knowing.
    Information,
    /// A menu with more actions opens.
    More,
    /// Text filters a list.
    Search,
    /// Something is taken away.
    Close,
    /// Every train stops and track power goes off.
    EmergencyStop,
    /// Track power.
    Power,
    /// A state is not known.
    Unknown,
}

/// Draws `mark` in the middle of `rect` at the size of small icons.
pub(crate) fn paint(painter: &Painter, kit: &Kit, rect: Rect, mark: Mark, colour: Color32) {
    paint_turned(painter, kit, rect, mark, colour, 0.0);
}

/// Draws `mark` in the middle of `rect` as large as `size`.
pub(crate) fn paint_sized(
    painter: &Painter,
    kit: &Kit,
    rect: Rect,
    mark: Mark,
    colour: Color32,
    size: LengthToken,
) {
    let frame = Frame {
        centre: rect.center(),
        scale: kit.length(size) / GRID,
        turn: Rot2::IDENTITY,
    };
    draw(painter, &frame, frame.stroke(kit, mark, colour), mark);
}

/// Draws `mark` as [`paint`] does, turned clockwise by `turn` in radians.
pub(crate) fn paint_turned(
    painter: &Painter,
    kit: &Kit,
    rect: Rect,
    mark: Mark,
    colour: Color32,
    turn: f32,
) {
    let frame = Frame {
        centre: rect.center(),
        scale: kit.length(LengthToken::SizeIconSmall) / GRID,
        turn: Rot2::from_angle(turn),
    };
    draw(painter, &frame, frame.stroke(kit, mark, colour), mark);
}

/// Where the grid of a mark lies on the screen.
struct Frame {
    centre: Pos2,
    scale: f32,
    turn: Rot2,
}

impl Frame {
    fn stroke(&self, kit: &Kit, mark: Mark, colour: Color32) -> Stroke {
        let width = match mark {
            Mark::EmergencyStop | Mark::Power => spwk_theme::api::RAILWAY_STROKE,
            Mark::Check
            | Mark::Radio
            | Mark::Expand
            | Mark::Error
            | Mark::Warning
            | Mark::Information
            | Mark::More
            | Mark::Search
            | Mark::Close
            | Mark::Unknown => kit.length(LengthToken::StrokeIcon) * self.scale,
        };
        Stroke::new(width, colour)
    }

    /// The place of a point of the grid.
    fn at(&self, x: f32, y: f32) -> Pos2 {
        let middle = Vec2::splat(GRID / 2.0);
        self.centre + self.turn * (pos2(x, y).to_vec2() - middle) * self.scale
    }
}

fn draw(painter: &Painter, frame: &Frame, stroke: Stroke, mark: Mark) {
    if !svg_outline::paint(
        painter,
        mark,
        frame.centre,
        GRID * frame.scale,
        frame.turn,
        stroke.color,
    ) {
        draw_path(painter, frame, stroke, mark);
    }
}

fn draw_path(painter: &Painter, frame: &Frame, stroke: Stroke, mark: Mark) {
    let (scale, colour) = (frame.scale, stroke.color);
    let at = |x, y| frame.at(x, y);
    let line = |points: Vec<Pos2>| {
        painter.add(Shape::line(points, stroke));
    };
    // Round caps on the open Tabler paths, independent of the painter's line endings.
    let outline = |points: &[Pos2]| {
        for &[start, end] in points.array_windows() {
            painter.line_segment([start, end], stroke);
        }
        for &point in points {
            painter.circle_filled(point, stroke.width / 2.0, colour);
        }
    };
    match mark {
        Mark::Check => outline(&[at(5.0, 12.0), at(10.0, 17.0), at(20.0, 7.0)]),
        Mark::Radio => {
            painter.circle_filled(at(12.0, 12.0), GRID / 6.0 * scale, colour);
        }
        Mark::Expand => outline(&[at(6.0, 9.0), at(12.0, 15.0), at(18.0, 9.0)]),
        Mark::Error => {
            painter.circle_stroke(at(12.0, 12.0), 9.0 * scale, stroke);
            outline(&[at(12.0, 8.0), at(12.0, 12.0)]);
            painter.circle_filled(at(12.0, 16.0), stroke.width / 2.0, colour);
        }
        Mark::Warning => {
            warning_outline(painter, frame, stroke);
            outline(&[at(12.0, 9.0), at(12.0, 13.0)]);
            painter.circle_filled(at(12.0, 16.0), stroke.width / 2.0, colour);
        }
        Mark::Information => {
            painter.circle_stroke(at(12.0, 12.0), 9.0 * scale, stroke);
            painter.circle_filled(at(12.0, 9.0), stroke.width / 2.0, colour);
            outline(&[
                at(11.0, 12.0),
                at(12.0, 12.0),
                at(12.0, 16.0),
                at(13.0, 16.0),
            ]);
        }
        Mark::Search => {
            painter.circle_stroke(at(10.0, 10.0), 7.0 * scale, stroke);
            outline(&[at(21.0, 21.0), at(15.0, 15.0)]);
        }
        Mark::Close => {
            outline(&[at(18.0, 6.0), at(6.0, 18.0)]);
            outline(&[at(6.0, 6.0), at(18.0, 18.0)]);
        }
        Mark::EmergencyStop => {
            let [near, far] = [8.3, 15.7];
            let corners = [
                (near, 3.0),
                (far, 3.0),
                (21.0, near),
                (21.0, far),
                (far, 21.0),
                (near, 21.0),
                (3.0, far),
                (3.0, near),
            ];
            let corners = corners.map(|(x, y)| at(x, y)).to_vec();
            painter.add(Shape::closed_line(corners, stroke));
            line(vec![at(7.5, 12.0), at(16.5, 12.0)]);
        }
        Mark::Power => {
            let radius = GRID / 3.0;
            let points = (0..=POWER_STEPS).map(|step| {
                let share = f32::from(step) / f32::from(POWER_STEPS);
                let angle = POWER_GAP + share * (TAU - 2.0 * POWER_GAP);
                at(12.0 + radius * angle.sin(), 13.0 - radius * angle.cos())
            });
            line(points.collect());
            line(vec![at(12.0, 3.0), at(12.0, 12.0)]);
        }
        Mark::Unknown => {
            line(vec![
                at(8.0, 8.5),
                at(9.5, 5.8),
                at(12.0, 5.0),
                at(14.5, 5.8),
                at(16.0, 8.5),
                at(14.5, 11.0),
                at(12.0, 12.5),
                at(12.0, 15.0),
            ]);
            painter.circle_filled(at(12.0, 19.0), stroke.width / 2.0, colour);
        }
        Mark::More => {
            for x in [5.0, 12.0, 19.0] {
                painter.circle_stroke(at(x, 12.0), scale, stroke);
            }
        }
    }
}

/// Circular corners of the Tabler alert triangle in the 24-unit view box.
fn warning_outline(painter: &Painter, frame: &Frame, stroke: Stroke) {
    const RADIUS: f32 = 1.914;
    const SEGMENTS: u8 = 6;
    let slope = 8.106_f32.atan2(13.534);
    let half = TAU / 2.0;
    let quarter = TAU / 4.0;
    let corners = [
        (3.893, 18.082, half + slope, quarter),
        (20.107, 18.082, quarter, -slope),
        (12.0, 4.583, -slope, slope - half),
    ];
    let points = corners.into_iter().flat_map(|(x, y, start, end)| {
        (0..=SEGMENTS).map(move |step| {
            let angle = start + (end - start) * f32::from(step) / f32::from(SEGMENTS);
            frame.at(x + RADIUS * angle.cos(), y + RADIUS * angle.sin())
        })
    });
    painter.add(Shape::closed_line(points.collect(), stroke));
}
