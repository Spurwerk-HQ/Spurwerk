// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The small marks that components draw on the icons' grid of 24 units (design system 09 §2).

use std::f32::consts::FRAC_1_SQRT_2;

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
}

/// Draws `mark` in the middle of `rect` at the size of small icons.
pub(crate) fn paint(painter: &Painter, kit: &Kit, rect: Rect, mark: Mark, colour: Color32) {
    paint_turned(painter, kit, rect, mark, colour, 0.0);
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
    let scale = kit.length(LengthToken::SizeIconSmall) / GRID;
    let turn = Rot2::from_angle(turn);
    let middle = Vec2::splat(GRID / 2.0);
    let at = |x: f32, y: f32| rect.center() + turn * (pos2(x, y).to_vec2() - middle) * scale;
    let stroke = Stroke::new(kit.length(LengthToken::StrokeIcon), colour);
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
        Mark::More => {
            for y in [5.0, 12.0, 19.0] {
                painter.circle_filled(at(12.0, y), stroke.width, colour);
            }
        }
    }
}
