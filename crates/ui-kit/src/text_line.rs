// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The line of a field that text is typed into (design system 11 §1 and §2).

use eframe::egui::Align2;
use eframe::egui::EventFilter;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Margin;
use eframe::egui::Response;
use eframe::egui::TextEdit;
use eframe::egui::Ui;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::field;
use crate::focus;
use crate::kit::Kit;

/// The keys that act on the text and not on the focus.
const TYPING_KEYS: EventFilter = EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};

/// Draws the editable line and its validation border.
pub(crate) fn show(
    ui: &mut Ui,
    kit: &Kit,
    id: Id,
    buffer: &mut String,
    error: Option<&str>,
) -> Response {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let hovered = ui
        .read_response(id)
        .is_some_and(|last| kit.shows_hover(&last));
    let border = kit.stroke(
        LengthToken::StrokeControl,
        field::border(ui, error, hovered),
    );
    let padding = kit.length(LengthToken::Space2) - border.width;
    let margin = Margin::from(vec2(padding, 0.0));
    let frame = Frame::NONE
        .fill(kit.colour(ColourToken::FieldFillRest))
        .stroke(border)
        .corner_radius(kit.radius(LengthToken::RadiusControl))
        .inner_margin(margin);
    let content = if ui.is_enabled() {
        ColourToken::FieldText
    } else {
        ColourToken::TextDisabled
    };
    let response = TextEdit::singleline(buffer)
        .id(id)
        .font(layout.font)
        .text_color(kit.colour(content))
        .frame(frame)
        .min_size(vec2(
            layout.minimum.x,
            kit.length(LengthToken::SizeControl).max(layout.minimum.y),
        ))
        .desired_width(f32::INFINITY)
        .align(Align2::LEFT_CENTER)
        .event_filter(TYPING_KEYS)
        .return_key(None)
        .show(ui)
        .response
        .response;
    if kit.shows_hover(&response) || kit.shows_press(&response) {
        crate::hover::paint_outline(ui, kit, response.rect);
    }
    if response.has_focus() || kit.shows_focus(ui, &response) {
        focus::paint_ring(ui, kit, response.rect);
    }
    response
}
