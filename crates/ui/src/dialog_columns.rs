// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Choices beside what they lead to, in a dialog with a preview (design system 12 §3).

use eframe::egui::Ui;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_DIALOG_WIDTH;
use spwk_ui_kit::api::Kit;

/// The width of the choices beside the preview.
const CHOICES_WIDTH: f32 = 296.0;

/// A side of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogSide {
    Choices,
    Preview,
}

/// Fills both sides, one below the other where the dialog is too narrow.
pub(crate) fn show(ui: &mut Ui, kit: &Kit, mut fill: impl FnMut(&mut Ui, DialogSide)) {
    let gap = kit.length(LengthToken::Space6);
    let beside = ui.available_width() - CHOICES_WIDTH - gap;
    if beside < MIN_DIALOG_WIDTH.get() {
        fill(ui, DialogSide::Choices);
        fill(ui, DialogSide::Preview);
        return;
    }
    ui.spacing_mut().item_spacing.x = gap;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(CHOICES_WIDTH);
            fill(ui, DialogSide::Choices);
        });
        ui.vertical(|ui| {
            ui.set_width(beside);
            fill(ui, DialogSide::Preview);
        });
    });
}
