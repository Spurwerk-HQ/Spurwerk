// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fixed result, action and independently scrollable stop report.

use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use super::StopBand;
use super::StopOutcome;
use super::with_symbol;
use crate::button::Button;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::safety_symbol::SafetySymbol;
use crate::text;

#[derive(Clone, Copy, Debug)]
pub(super) struct Labels<'a> {
    pub(super) status: &'a str,
    pub(super) action: &'a str,
    pub(super) details: &'a str,
}

/// Leave space for the title, outcome and at least one report.
pub(super) fn needed(ui: &Ui, kit: &Kit, available: f32, button: Button<'_>) -> bool {
    let line = kit
        .theme()
        .text_style(TextToken::BodyStrong)
        .line_height
        .get();
    let gap = kit.length(LengthToken::Space2);
    let report = kit.length(LengthToken::SizeIcon) + gap + kit.length(LengthToken::SizeControl);
    available < 3.0 * line + 4.0 * gap + kit.length(LengthToken::SizeTargetMin)
        || ui.available_width() < button.width(ui, kit) + report + 3.0 * gap
}

impl StopBand<'_> {
    pub(super) fn summary(self, ui: &mut Ui, kit: &Kit, id: Id, labels: Labels<'_>) {
        let result = id.with("summary");
        let caption = TextToken::Caption;
        let size = LengthToken::SizeIcon;
        let padding = kit.length(LengthToken::Space1);
        ui.spacing_mut().item_spacing = vec2(padding, padding);
        let symbol = |ui: &Ui, rect: eframe::egui::Rect| {
            if matches!(self.outcome, Some((StopOutcome::Confirmed, _))) {
                mark::paint(
                    ui.painter(),
                    kit,
                    rect,
                    Mark::Check,
                    kit.colour(ColourToken::StatusSuccess),
                );
            } else {
                let colour = ColourToken::StatusWarning;
                kit.protect(ui.painter(), rect, colour);
                SafetySymbol::Warning.paint(
                    ui.painter(),
                    kit,
                    rect.center(),
                    size,
                    kit.colour(colour),
                );
            }
        };
        with_symbol(ui, kit, symbol, |ui| {
            text::paragraph(
                ui,
                kit,
                result,
                labels.status,
                (caption, ColourToken::TextPrimary),
            );
        });
        ui.accesskit_node_builder(result, |node| node.set_live(Live::Assertive));
        let height = kit
            .theme()
            .text_style(caption)
            .line_height
            .get()
            .max(kit.length(LengthToken::SizeTargetMin));
        let region = id.with("reports");
        let view = ScrollArea::vertical()
            .id_salt(region)
            .min_scrolled_height(height)
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.heading(ui, kit, id);
                self.details(ui, kit, id);
                if focus::focused(ui) == Some(region) {
                    if keys::take(ui, Key::PageDown) {
                        ui.scroll_with_delta(vec2(0.0, -height));
                    } else if keys::take(ui, Key::PageUp) {
                        ui.scroll_with_delta(vec2(0.0, height));
                    }
                }
            });
        let response = ui.interact(view.inner_rect, region, Sense::focusable_noninteractive());
        response.widget_info(|| WidgetInfo::labeled(Role::ScrollView, true, labels.details));
        if response.has_focus() && focus::is_visible(ui) {
            focus::paint_ring(ui, kit, view.inner_rect);
        }
    }
}
