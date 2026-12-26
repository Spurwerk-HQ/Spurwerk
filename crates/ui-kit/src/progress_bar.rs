// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How far work has come (design system 12 §9).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::kit::Kit;
use crate::text;

const WHOLE: u8 = 100;

/// Work whose end is known.
#[derive(Clone, Copy, Debug)]
#[must_use = "a progress bar does nothing until it is shown"]
pub struct ProgressBar<'a> {
    key: IdSalt,
    label: &'a str,
    text: &'a str,
}

impl<'a> ProgressBar<'a> {
    /// A bar for the work `label`, where `text` says how far it is, with a key that is unique among
    /// the elements beside it and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, text: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            text,
        }
    }

    /// Adds the bar to `ui` below its text; more than 100 per cent counts as 100.
    pub fn show(self, ui: &mut Ui, kit: &Kit, percent: u8) {
        let percent = percent.min(WHOLE);
        let id = ui.make_persistent_id(self.key);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
            let style = (TextToken::Body, ColourToken::TextPrimary);
            text::paragraph(ui, kit, id.with("text"), self.text, style);

            let height = kit.length(LengthToken::Space1);
            let (_, place) = ui.allocate_space(vec2(ui.available_width(), height));
            let share = f32::from(percent) / f32::from(WHOLE);
            let done = place.with_max_x(place.left() + place.width() * share);
            let border = kit.stroke(LengthToken::StrokeHairline, ColourToken::ProgressBorder);
            let painter = ui.painter();
            painter.rect_filled(place, 0.0, kit.colour(ColourToken::ProgressTrack));
            painter.rect_filled(done, 0.0, kit.colour(ColourToken::ProgressFill));
            painter.rect_stroke(place, 0.0, border, StrokeKind::Outside);

            let bar = ui.interact(place, id, Sense::hover());
            let role = Role::ProgressIndicator;
            bar.widget_info(|| WidgetInfo::labeled(role, true, self.label));
            ui.accesskit_node_builder(id, |node| {
                node.set_min_numeric_value(0.0);
                node.set_max_numeric_value(WHOLE.into());
                node.set_numeric_value(percent.into());
                node.set_value(self.text);
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    #[test]
    fn tells_how_far_the_work_is() {
        for (percent, expected) in [(0, 0.0), (40, 40.0), (250, 100.0)] {
            let harness = harness(Platform::Windows, (), move |ui, kit, ()| {
                ProgressBar::new("bar", "Saving", "Saving: 40 %").show(ui, kit, percent);
            });
            let bar = harness.get_by_role_and_label(Role::ProgressIndicator, "Saving");
            let bar = bar.accesskit_node();
            assert_eq!(bar.numeric_value(), Some(expected));
            assert_eq!(bar.max_numeric_value(), Some(100.0));
            assert_eq!(bar.value().as_deref(), Some("Saving: 40 %"));
        }
    }
}
