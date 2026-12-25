// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The reserved place of the safety controls (design system 16 §2).

use eframe::egui::Align2;
use eframe::egui::Area;
use eframe::egui::Id;
use eframe::egui::Order;
use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;

/// Adds the row of the safety controls to `ui` and draws `controls` at its trailing end, above
/// every dialog, menu and tooltip of the window.
///
/// A window has one such row.
pub fn show_safety_row<T>(ui: &mut Ui, kit: &Kit, controls: impl FnOnce(&mut Ui) -> T) -> T {
    let margin = kit.length(LengthToken::Space1);
    let height = kit.length(LengthToken::SizeSafetyMin) + 2.0 * margin;
    let width = ui.available_width();
    let (_, row) = ui.allocate_space(vec2(width, height));
    Area::new(Id::unique(("safety-row", ui.viewport_id())))
        .order(Order::TOP)
        .movable(false)
        .constrain(false)
        .fade_in(false)
        .pivot(Align2::RIGHT_CENTER)
        .fixed_pos(row.right_center())
        .show(ui, |ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space4);
            ui.horizontal(controls).inner
        })
        .inner
}
