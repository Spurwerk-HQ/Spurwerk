// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The small marks that components draw on the icons' grid of 24 units (design system 09 §2).

use std::f32::consts::FRAC_1_SQRT_2;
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

const GRID: f32 = 24.0;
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
    let stroke = Stroke::new(kit.length(LengthToken::StrokeIcon), colour);
    draw(painter, &frame, stroke, mark);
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
    let stroke = Stroke::new(kit.length(LengthToken::StrokeIcon), colour);
    draw(painter, &frame, stroke, mark);
}

/// Where the grid of a mark lies on the screen.
struct Frame {
    centre: Pos2,
    scale: f32,
    turn: Rot2,
}

impl Frame {
    /// The place of a point of the grid.
    fn at(&self, x: f32, y: f32) -> Pos2 {
        let middle = Vec2::splat(GRID / 2.0);
        self.centre + self.turn * (pos2(x, y).to_vec2() - middle) * self.scale
    }
}

fn draw(painter: &Painter, frame: &Frame, stroke: Stroke, mark: Mark) {
    let (scale, colour) = (frame.scale, stroke.color);
    let at = |x, y| frame.at(x, y);
    let line = |points: Vec<Pos2>| {
        painter.add(Shape::line(points, stroke));
    };
    match mark {
        Mark::Check => line(vec![at(5.0, 12.5), at(9.5, 17.0), at(19.0, 7.5)]),
        Mark::Radio => {
            painter.circle_filled(at(12.0, 12.0), GRID / 6.0 * scale, colour);
        }
        Mark::Expand => line(vec![at(7.0, 9.5), at(12.0, 14.5), at(17.0, 9.5)]),
        Mark::Error => {
            let radius = GRID * FRAC_1_SQRT_2 / 2.0;
            painter.circle_stroke(at(12.0, 12.0), radius * scale, stroke);
            line(vec![at(12.0, 7.5), at(12.0, 12.5)]);
            painter.circle_filled(at(12.0, 16.0), stroke.width / 2.0, colour);
        }
        Mark::Warning => {
            let corners = vec![at(12.0, 4.0), at(21.0, 19.5), at(3.0, 19.5)];
            painter.add(Shape::closed_line(corners, stroke));
            line(vec![at(12.0, 9.5), at(12.0, 13.5)]);
            painter.circle_filled(at(12.0, 16.5), stroke.width / 2.0, colour);
        }
        Mark::Information => {
            let radius = GRID * FRAC_1_SQRT_2 / 2.0;
            painter.circle_stroke(at(12.0, 12.0), radius * scale, stroke);
            painter.circle_filled(at(12.0, 8.0), stroke.width / 2.0, colour);
            line(vec![at(12.0, 11.5), at(12.0, 16.5)]);
        }
        Mark::Search => {
            painter.circle_stroke(at(10.5, 10.5), GRID / 4.0 * scale, stroke);
            line(vec![at(15.0, 15.0), at(20.0, 20.0)]);
        }
        Mark::Close => {
            line(vec![at(7.0, 7.0), at(17.0, 17.0)]);
            line(vec![at(17.0, 7.0), at(7.0, 17.0)]);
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
            for y in [5.0, 12.0, 19.0] {
                painter.circle_filled(at(12.0, y), stroke.width, colour);
            }
        }
    }
}
