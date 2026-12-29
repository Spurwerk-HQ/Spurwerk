// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the check box and the switch have in common: a mark with a label beside it.

use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::field;
use crate::focus;
use crate::hover;
use crate::keys;
use crate::kit::Kit;
use crate::text;

/// An option that a click on its mark or its label toggles.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OptionRow<'a> {
    pub(crate) id: Id,
    pub(crate) label: &'a str,
    pub(crate) hint: Option<&'a str>,
    pub(crate) role: Role,
    pub(crate) toggled: Toggled,
    pub(crate) mark_size: Vec2,
}

/// Where and in which colours the mark stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MarkLook {
    pub(crate) place: Rect,
    pub(crate) border: ColourToken,
    /// The colour of the label.
    pub(crate) content: ColourToken,
    pub(crate) is_enabled: bool,
}

impl OptionRow<'_> {
    /// Adds the row to `ui` with the mark that `paint` draws; returns whether the user chose it.
    pub(crate) fn show(self, ui: &mut Ui, kit: &Kit, paint: impl FnOnce(&Ui, MarkLook)) -> bool {
        let place = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
            let gap = kit.length(LengthToken::Space2);
            let mark = self.mark_size;
            let widest = ui.available_width() - mark.x - gap;
            let layout = ControlLayout::new(ui, ControlRole::Action);
            let label = text::wrapped(ui, self.label, layout.font, widest);
            let height = kit
                .length(LengthToken::SizeControl)
                .max(layout.minimum.y)
                .max(label.size().y);
            let (_, rect) = ui.allocate_space(vec2(mark.x + gap + label.size().x, height));
            let response = ui.interact(rect, self.id, Sense::click());
            if response.clicked() {
                response.request_focus();
                keys::take_activation(ui);
            }
            response.widget_info(|| WidgetInfo::labeled(self.role, ui.is_enabled(), self.label));
            ui.accesskit_node_builder(self.id, |node| node.set_toggled(self.toggled));

            let is_hovered = kit.shows_hover(&response);
            let (border, content) = if !response.enabled() {
                (ColourToken::BorderHairline, ColourToken::TextDisabled)
            } else if is_hovered {
                (ColourToken::FieldBorderHover, ColourToken::TextPrimary)
            } else {
                (ColourToken::CheckBoxRest, ColourToken::TextPrimary)
            };
            let corner = rect.left_center() - vec2(0.0, mark.y / 2.0);
            let place = Rect::from_min_size(corner, mark);
            let look = MarkLook {
                place,
                border,
                content,
                is_enabled: response.enabled(),
            };
            paint(ui, look);
            if is_hovered {
                hover::paint_outline(ui, kit, place);
            }
            let beside = rect.with_min_x(place.right() + gap);
            text::paint_line(ui, beside, label, kit.colour(content));
            if kit.shows_focus(ui, &response) {
                focus::paint_ring(ui, kit, rect);
            }
            field::explain(ui, kit, self.id, None, self.hint);
            response.clicked()
        });
        place.inner
    }
}
