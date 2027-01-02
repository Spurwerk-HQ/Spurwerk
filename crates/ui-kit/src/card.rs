// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The framed cards of a panel, each for one thing that the user operates (design system 15 §6).

use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::InnerResponse;
use eframe::egui::Margin;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::container::Container;
use crate::kit::Kit;

/// The width of a card in heights of a control.
const WIDTH_IN_CONTROLS: f32 = 10.0;
/// Shows `count` cards beside and below each other, as many in a row as `ui` has room for.
pub fn show_cards(ui: &mut Ui, kit: &Kit, count: usize, mut show: impl FnMut(&mut Ui, usize)) {
    let gap = kit.length(LengthToken::Space3);
    let room = ui.available_width();
    let width = (kit.length(LengthToken::SizeControl) * WIDTH_IN_CONTROLS).min(room);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a window has room for a few cards"
    )]
    let columns = (((room + gap) / (width + gap)) as usize).max(1);
    let indices: Vec<_> = (0..count).collect();
    ui.spacing_mut().item_spacing = Vec2::splat(gap);
    for row in indices.chunks(columns) {
        ui.horizontal_top(|ui| {
            for index in row {
                ui.vertical(|ui| {
                    ui.set_width(width);
                    show(ui, *index);
                });
            }
        });
    }
}

/// Draws `content` into a card over the whole width of `ui`, as a group with this ID and name.
pub(crate) fn show<T>(
    ui: &mut Ui,
    kit: &Kit,
    (id, name): (Id, &str),
    content: impl FnOnce(&mut Ui) -> T,
) -> InnerResponse<T> {
    let group = Container {
        id,
        role: Role::Group,
        name,
    };
    let frame = Frame::NONE
        .stroke(kit.stroke(LengthToken::StrokeHairline, ColourToken::BorderHairline))
        .inner_margin(Margin::from(kit.length(LengthToken::Space3)));
    frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        group.show(ui, content)
    })
}
