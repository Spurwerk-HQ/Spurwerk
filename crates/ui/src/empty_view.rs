// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a view shows while it has no content (design system 13 §12).

use eframe::egui::Rect;
use eframe::egui::Ui;
use eframe::egui::pos2;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_DIALOG_WIDTH;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

/// Says with `text` what belongs into the view and offers `action`, which brings it; returns
/// whether the user chose that.
pub(crate) fn show(ui: &mut Ui, kit: &Kit, text: &str, action: &str) -> bool {
    Paragraph::new("empty", text).show(ui, kit);
    ui.add_space(kit.length(LengthToken::Space2));
    Button::new("fill", action).show(ui, kit).clicked()
}

/// The middle of `view` below its upper third, at most as wide as a small dialog.
pub(crate) fn middle(view: Rect, kit: &Kit) -> Rect {
    let around = kit.length(LengthToken::Space4);
    let width = view.width() - 2.0 * around;
    let width = width.clamp(0.0, MIN_DIALOG_WIDTH.get());
    let start = pos2(
        view.center().x - width / 2.0,
        view.top() + view.height() / 3.0,
    );
    Rect::from_min_max(start, pos2(start.x + width, view.bottom()))
}
