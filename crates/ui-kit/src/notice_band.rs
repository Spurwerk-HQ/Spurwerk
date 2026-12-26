// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A message across the window that stays until the user answers it (design system 16 §6).

use eframe::egui::AsIdSalt;
use eframe::egui::Frame;
use eframe::egui::IdSalt;
use eframe::egui::Margin;
use eframe::egui::Ui;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::container::Container;
use crate::focus;
use crate::kit::Kit;
use crate::text;

/// A notice that is no safety event.
#[derive(Clone, Copy, Debug)]
#[must_use = "a notice band does nothing until it is shown"]
pub struct NoticeBand<'a> {
    key: IdSalt,
    label: &'a str,
    text: &'a str,
    actions: &'a [&'a str],
    focus: BandFocus,
}

/// Whether the band takes the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BandFocus {
    Left,
    Taken,
}

impl<'a> NoticeBand<'a> {
    /// A band called `label` that says `text` and offers `actions`, with a key that is unique
    /// among the elements beside it and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, text: &'a str, actions: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            text,
            actions,
            focus: BandFocus::Left,
        }
    }

    /// Puts the focus on the first action.
    pub const fn focused(mut self) -> Self {
        self.focus = BandFocus::Taken;
        self
    }

    /// Adds the band to `ui` over its whole width and returns the action that the user chose.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Option<usize> {
        let id = ui.make_persistent_id(self.key);
        let band = Container {
            id,
            role: Role::Group,
            name: self.label,
        };
        let gap = kit.length(LengthToken::Space2);
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::SurfacePanel))
            .stroke(kit.stroke(LengthToken::StrokeControl, ColourToken::BorderControl))
            .inner_margin(Margin::from(gap));
        frame
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = gap;
                band.show(ui, |ui| {
                    let message = id.with("text");
                    let style = (TextToken::Body, ColourToken::TextPrimary);
                    text::paragraph(ui, kit, message, self.text, style);
                    ui.accesskit_node_builder(message, |node| node.set_live(Live::Polite));
                    let actions = ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        let buttons = self.actions.iter().enumerate();
                        let buttons = buttons.map(|(index, label)| Button::new(index, label));
                        if self.focus == BandFocus::Taken
                            && let Some(first) = buttons.clone().next()
                        {
                            focus::move_to(ui, first.id(ui));
                        }
                        let clicked: Vec<_> = buttons
                            .map(|button| button.show(ui, kit).clicked())
                            .collect();
                        clicked.into_iter().position(|clicked| clicked)
                    });
                    actions.inner
                })
            })
            .inner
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
    fn announces_its_text_and_answers_its_buttons() {
        let mut harness = harness(Platform::Windows, None, |ui, kit, chosen| {
            let band = NoticeBand::new("band", "Notice", "Read me", &["Close", "Never again"]);
            let band = if chosen.is_none() {
                band.focused()
            } else {
                band
            };
            *chosen = band.show(ui, kit).or(*chosen);
        });
        harness.get_by_role_and_label(Role::Group, "Notice");
        let text = harness.get_by_value("Read me");
        assert_eq!(text.accesskit_node().live(), Live::Polite);
        assert!(harness.get_by_label("Close").is_focused());
        harness.get_by_label("Never again").click();
        harness.run();
        assert_eq!(*harness.state(), Some(1));
    }
}
