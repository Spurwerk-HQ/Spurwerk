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
    /// The value is wrong.
    Error,
    /// A menu with more actions opens.
    More,
    /// An answer is awaited.
    Busy,
}

/// Draws `mark` in the middle of `rect` at the size of small icons.
pub(crate) fn paint(painter: &Painter, kit: &Kit, rect: Rect, mark: Mark, colour: Color32) {
    let size = kit.length(LengthToken::SizeIconSmall);
    let scale = size / GRID;
    let origin = rect.center() - Vec2::splat(size / 2.0);
    let at = |x: f32, y: f32| origin + pos2(x, y).to_vec2() * scale;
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
        Mark::Busy => {
            for x in [5.0, 12.0, 19.0] {
                painter.circle_filled(at(x, 12.0), stroke.width, colour);
            }
        }
        Mark::More => {
            for y in [5.0, 12.0, 19.0] {
                painter.circle_filled(at(12.0, y), stroke.width, colour);
            }
        }
    }
}
