// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines of a field for longer text (design system 11 §1).

use std::borrow::Cow;

use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Margin;
use eframe::egui::Response;
use eframe::egui::ScrollArea;
use eframe::egui::TextBuffer;
use eframe::egui::TextEdit;
use eframe::egui::Ui;
use eframe::egui::vec2;
use spwk_shared_kernel::api::plain_text;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::hover;
use crate::kit::Kit;
use crate::text_field::FieldAccess;
use crate::text_line;
use crate::text_line::TYPING_KEYS;

/// The lines that an empty field shows.
const LEAST_LINES: usize = 3;
/// The lines up to which the field grows before it scrolls.
const MOST_LINES: f32 = 8.0;

/// A framed text of several lines.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TextArea<'a> {
    pub(crate) access: FieldAccess,
    pub(crate) error: Option<&'a str>,
}

impl TextArea<'_> {
    /// Adds the text of `buffer` to `ui` over its whole width.
    pub(crate) fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        id: Id,
        buffer: &mut dyn TextBuffer,
    ) -> Response {
        let border = text_line::border(ui, kit, id, self.access, self.error);
        let padding = vec2(
            kit.length(LengthToken::Space2) - border.width,
            kit.length(LengthToken::Space1),
        );
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::FieldFillRest))
            .stroke(border)
            .corner_radius(kit.radius(LengthToken::RadiusControl))
            .inner_margin(Margin::from(padding));
        let colour = if ui.is_enabled() {
            ColourToken::FieldText
        } else {
            ColourToken::TextDisabled
        };
        let font = kit.font(TextToken::Body);
        let line = ui.fonts_mut(|fonts| fonts.row_height(&font));
        let shown = frame.show(ui, |ui| {
            let text = TextEdit::multiline(buffer)
                .id(id)
                .font(font)
                .text_color(kit.colour(colour))
                .frame(Frame::NONE)
                .desired_width(f32::INFINITY)
                .desired_rows(LEAST_LINES)
                .event_filter(TYPING_KEYS);
            ScrollArea::vertical()
                .id_salt(id)
                .max_height(line * MOST_LINES)
                .auto_shrink([false, true])
                .show(ui, |ui| text.show(ui).response.response)
                .inner
        });
        if shown.inner.changed()
            && let Cow::Owned(plain) = plain_text(buffer.as_str())
        {
            buffer.replace_with(&plain);
        }
        if self.access == FieldAccess::Editable && kit.shows_hover(&shown.inner) {
            hover::paint_outline(ui, kit, shown.response.rect);
        }
        if shown.inner.has_focus() || kit.shows_focus(ui, &shown.inner) {
            focus::paint_ring(ui, kit, shown.response.rect);
        }
        shown.inner
    }
}
