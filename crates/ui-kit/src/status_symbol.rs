// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The symbols of a status (design system 03 §6).

use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;

/// A status that a symbol stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Something is wrong.
    Error,
    /// Something may be wrong.
    Warning,
    /// Something is worth knowing.
    Information,
}

/// Draws the symbol of `status` around `centre` on a ground of its own, so that it stands out from
/// a drawing.
pub fn paint_status(painter: &Painter, kit: &Kit, centre: Pos2, status: Status) {
    let (mark, colour) = match status {
        Status::Error => (Mark::Error, ColourToken::StatusError),
        Status::Warning => (Mark::Warning, ColourToken::StatusWarning),
        Status::Information => (Mark::Information, ColourToken::TextPrimary),
    };
    let size = kit.length(LengthToken::SizeIconSmall);
    let radius = size / 2.0 + kit.length(LengthToken::StrokeIcon);
    let ground = kit
        .safety_surface(colour)
        .unwrap_or_else(|| kit.colour(ColourToken::SurfacePanel));
    painter.circle_filled(centre, radius, ground);
    let place = Rect::from_center_size(centre, Vec2::splat(size));
    mark::paint(painter, kit, place, mark, kit.colour(colour));
}
