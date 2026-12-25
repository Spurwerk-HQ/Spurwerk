// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The symbols of the safety controls, which no icon set replaces (design system 16 §3 and §4).

use std::f32::consts::TAU;

use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::Vec2;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;

/// The icons' grid (design system 09 §2).
const GRID: f32 = 24.0;

/// Half the opening of the power symbol, as a part of a full turn.
const HALF_GAP: f32 = 0.11;

/// The straight pieces that the arc of the power symbol is drawn with.
const ARC_PIECES: u8 = 24;

/// A symbol of a safety control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SafetySymbol {
    /// A circle open at the top with a bar through the gap.
    Power,
    /// A triangle with an exclamation mark.
    Warning,
    /// An octagon with a horizontal bar.
    Stop,
}

impl SafetySymbol {
    /// Draws the symbol around `centre` in the size of `size`.
    pub(crate) fn paint(
        self,
        painter: &Painter,
        kit: &Kit,
        centre: Pos2,
        size: LengthToken,
        colour: Color32,
    ) {
        let scale = kit.length(size) / GRID;
        let origin = centre - Vec2::splat(kit.length(size) / 2.0);
        let at = |[x, y]: [f32; 2]| origin + Vec2::from([x, y]) * scale;
        let stroke = Stroke::new(kit.length(LengthToken::StrokeIcon), colour);
        let line = |points: Vec<Pos2>| {
            painter.add(Shape::line(points, stroke));
        };
        match self {
            Self::Power => {
                line(power_arc().map(at).collect());
                line([[12.0, 3.5], [12.0, 11.5]].map(at).to_vec());
            }
            Self::Warning => {
                let corners = [[12.0, 4.0], [21.0, 20.0], [3.0, 20.0]];
                painter.add(Shape::closed_line(corners.map(at).to_vec(), stroke));
                line([[12.0, 10.0], [12.0, 14.0]].map(at).to_vec());
                painter.circle_filled(at([12.0, 17.0]), stroke.width / 2.0, colour);
            }
            Self::Stop => {
                painter.add(Shape::closed_line(octagon().map(at).collect(), stroke));
                line([[8.0, 12.0], [16.0, 12.0]].map(at).to_vec());
            }
        }
    }
}

/// The corners of a regular octagon with a flat top, on the grid.
fn octagon() -> impl Iterator<Item = [f32; 2]> {
    const CORNERS: u8 = 8;
    const CENTRE: f32 = GRID / 2.0;
    const RADIUS: f32 = 9.7;
    (0..CORNERS).map(|corner| {
        let turn = (f32::from(corner) + 0.5) / f32::from(CORNERS);
        let (sine, cosine) = (turn * TAU).sin_cos();
        [CENTRE + RADIUS * sine, CENTRE - RADIUS * cosine]
    })
}

/// The points of the circle from one side of the gap at the top to the other, on the grid.
fn power_arc() -> impl Iterator<Item = [f32; 2]> {
    const CENTRE: [f32; 2] = [12.0, 13.0];
    const RADIUS: f32 = 8.0;
    (0..=ARC_PIECES).map(|piece| {
        let part = f32::from(piece) / f32::from(ARC_PIECES);
        let turn = HALF_GAP + part * (1.0 - 2.0 * HALF_GAP);
        let (sine, cosine) = (turn * TAU).sin_cos();
        let [x, y] = CENTRE;
        [x + RADIUS * sine, y - RADIUS * cosine]
    })
}
