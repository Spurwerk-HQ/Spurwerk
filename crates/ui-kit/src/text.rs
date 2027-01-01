// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Text that components draw.

use std::sync::Arc;

use eframe::egui::Color32;
use eframe::egui::FontId;
use eframe::egui::Galley;
use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::pos2;
use eframe::egui::text::LayoutJob;
use eframe::egui::text::TextWrapping;
use spwk_theme::api::ColourToken;
use spwk_theme::api::TextToken;

use crate::kit::Kit;

/// The characters after which a text wraps (design system 04 §7).
const LINE_CHARACTERS: f32 = 80.0;

/// Lays `text` out in one line, cut with an ellipsis where it is wider than `max_width`.
pub(crate) fn line(ui: &Ui, text: &str, font: FontId, max_width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, Color32::PLACEHOLDER);
    job.wrap = TextWrapping::truncate_at_width(max_width);
    ui.painter().layout_job(job)
}

/// Wraps a control label at its available width without cutting off the last line.
pub(crate) fn wrapped(ui: &Ui, text: &str, font: FontId, width: f32) -> Arc<Galley> {
    ui.painter()
        .layout(text.to_owned(), font, Color32::PLACEHOLDER, width.max(0.0))
}

/// Draws a label at the left edge of `rect`, centred between top and bottom.
pub(crate) fn paint_line(ui: &Ui, rect: Rect, line: Arc<Galley>, colour: Color32) {
    let position = pos2(rect.left(), rect.center().y - line.size().y / 2.0);
    ui.painter().galley(position, line, colour);
}

/// Adds a text that wraps, with a node of its own for assistive technology.
pub(crate) fn paragraph(
    ui: &mut Ui,
    kit: &Kit,
    id: Id,
    text: &str,
    (style, colour): (TextToken, ColourToken),
) -> Response {
    let font = kit.font(style);
    let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
    let width = ui.available_width().min(LINE_CHARACTERS * digit);
    let mut job = LayoutJob::simple(text.to_owned(), font, kit.colour(colour), width);
    let line_height = kit.theme().text_style(style).line_height.get();
    for section in &mut job.sections {
        section.format.line_height = Some(line_height);
    }

    let galley = ui.painter().layout_job(job);
    let (_, rect) = ui.allocate_space(galley.size());
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), text));
    kit.protect(ui.painter(), rect, colour);
    ui.painter().galley(rect.min, galley, kit.colour(colour));
    response
}
