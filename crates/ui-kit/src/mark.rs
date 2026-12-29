// SPDX-License-Identifier: GPL-3.0-or-later AND MIT
// SPDX-FileCopyrightText: The Spurwerk contributors
// SPDX-FileCopyrightText: 2020-2026 Paweł Kuna

//! The small marks that components draw on the icons' grid of 24 units (design system 09 §2).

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
    /// A state is not known.
    Unknown,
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
    if svg_outline::paint(painter, mark, rect.center(), GRID * scale, turn, colour) {
        return;
    }
    let middle = Vec2::splat(GRID / 2.0);
    let at = |x: f32, y: f32| rect.center() + turn * (pos2(x, y).to_vec2() - middle) * scale;
    let stroke = Stroke::new(kit.length(LengthToken::StrokeIcon) * scale, colour);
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
        Mark::Busy => {
            for x in [5.0, 12.0, 19.0] {
                painter.circle_filled(at(x, 12.0), stroke.width, colour);
            }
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
        Mark::Search => {
            painter.circle_stroke(at(10.0, 10.0), 7.0 * scale, stroke);
            outline(&[at(21.0, 21.0), at(15.0, 15.0)]);
        }
        Mark::Close => {
            outline(&[at(18.0, 6.0), at(6.0, 18.0)]);
            outline(&[at(6.0, 6.0), at(18.0, 18.0)]);
        }
        Mark::More => {
            for x in [5.0, 12.0, 19.0] {
                painter.circle_stroke(at(x, 12.0), scale, stroke);
            }
        }
    }
}
