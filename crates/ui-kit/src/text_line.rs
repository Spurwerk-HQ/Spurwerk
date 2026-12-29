// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The line of a field that text is typed into (design system 11 §1 and §2).

use eframe::egui::Align2;
use eframe::egui::EventFilter;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Margin;
use eframe::egui::Response;
use eframe::egui::RichText;
use eframe::egui::Stroke;
use eframe::egui::TextBuffer;
use eframe::egui::TextEdit;
use eframe::egui::Ui;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::field;
use crate::focus;
use crate::hover;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::text;
use crate::text_field::FieldAccess;

/// The keys that act on the text and not on the focus.
pub(crate) const TYPING_KEYS: EventFilter = EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};

/// A framed line of text, with or without a unit at its end.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TextLine<'a> {
    pub(crate) access: FieldAccess,
    pub(crate) error: Option<&'a str>,
    pub(crate) font: TextToken,
    /// Shown behind the text, which then stands at the end of the line.
    pub(crate) unit: Option<&'a str>,
    /// Shown while the line holds no text.
    pub(crate) placeholder: &'a str,
    /// Shown before the text.
    pub(crate) mark: Option<Mark>,
    /// The width that stays free after the text for something else.
    pub(crate) space_at_end: f32,
}

impl TextLine<'_> {
    /// Adds the line with the text of `buffer` to `ui` over its whole width.
    pub(crate) fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        id: Id,
        buffer: &mut dyn TextBuffer,
    ) -> Response {
        let role = if self.mark == Some(Mark::Search) {
            ControlRole::Search
        } else {
            ControlRole::Action
        };
        let layout = ControlLayout::new(ui, role);
        let border = border(ui, kit, id, self.access, self.error);
        let padding = kit.length(LengthToken::Space2) - border.width;
        let width = ui.available_width();
        let unit = self.unit.map(|unit| {
            let font = layout.font.clone();
            text::line(ui, unit, font, width)
        });
        let mut margin = Margin::from(vec2(padding, 0.0));
        if let Some(unit) = &unit {
            let end = padding + kit.length(LengthToken::Space1) + unit.size().x;
            margin.right = Margin::from(vec2(end, 0.0)).right;
        }
        if self.space_at_end > 0.0 {
            margin.right = Margin::from(vec2(self.space_at_end, 0.0)).right;
        }
        let icon = kit.length(LengthToken::SizeIconSmall);
        if self.mark.is_some() {
            let start = padding + icon + kit.length(LengthToken::Space1);
            margin.left = Margin::from(vec2(start, 0.0)).left;
        }
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::FieldFillRest))
            .stroke(border)
            .corner_radius(kit.radius(LengthToken::RadiusControl))
            .inner_margin(margin);
        let [content, unit_colour] = if ui.is_enabled() {
            [ColourToken::FieldText, ColourToken::FieldUnit]
        } else {
            [ColourToken::TextDisabled; 2]
        };
        let align = if self.font == TextToken::Number {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        };
        let hint = RichText::new(self.placeholder)
            .font(layout.font.clone())
            .color(kit.colour(ColourToken::FieldHint));
        let response = TextEdit::singleline(buffer)
            .id(id)
            .font(if self.font == TextToken::Number {
                kit.font(self.font)
            } else {
                layout.font
            })
            .text_color(kit.colour(content))
            .hint_text(hint)
            .frame(frame)
            .min_size(vec2(
                layout.minimum.x,
                kit.length(LengthToken::SizeControl).max(layout.minimum.y),
            ))
            .desired_width(f32::INFINITY)
            .align(align)
            .event_filter(TYPING_KEYS)
            .return_key(None)
            .show(ui)
            .response
            .response;
        if self.access == FieldAccess::Editable && kit.shows_hover(&response) {
            hover::paint_outline(ui, kit, response.rect);
        }
        if let Some(mark) = self.mark {
            let mut place = response.rect;
            place.min.x += border.width + padding;
            place.max.x = place.min.x + icon;
            let colour = kit.colour(ColourToken::FieldHint);
            mark::paint(ui.painter(), kit, place, mark, colour);
        }
        if let Some(unit) = unit {
            let mut place = response.rect;
            place.min.x = place.max.x - padding - border.width - unit.size().x;
            text::paint_line(ui, place, unit, kit.colour(unit_colour));
        }
        if response.has_focus() || kit.shows_focus(ui, &response) {
            focus::paint_ring(ui, kit, response.rect);
        }
        response
    }
}

/// The border of the frame around the text of the field `id`.
pub(crate) fn border(
    ui: &Ui,
    kit: &Kit,
    id: Id,
    access: FieldAccess,
    error: Option<&str>,
) -> Stroke {
    match access {
        FieldAccess::ReadOnly => Stroke {
            color: kit.colour(ColourToken::FieldFillRest),
            ..kit.stroke(LengthToken::StrokeControl, ColourToken::FieldBorderRest)
        },
        FieldAccess::Editable => {
            let hovered = ui
                .read_response(id)
                .is_some_and(|last| kit.shows_hover(&last));
            let border = field::border(ui, error, hovered);
            kit.stroke(LengthToken::StrokeControl, border)
        }
    }
}
