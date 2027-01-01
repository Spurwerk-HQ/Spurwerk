// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A message across the window that stays until the user answers it (design system 16 §6).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Margin;
use eframe::egui::Ui;
use flieder_egui::Notice;
use flieder_egui::NoticeStyle;
use flieder_egui::Severity;
use flieder_egui::inputs::Choice;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;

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
        let style = NoticeStyle {
            background: kit.colour(ColourToken::SurfacePanel),
            foreground: kit.colour(ColourToken::TextPrimary),
            padding: Margin::from(kit.length(LengthToken::Space2)),
            radius: kit.radius(LengthToken::RadiusControl),
        };
        let notice = Notice::new(self.text, Severity::Warning, style).with_id(id);
        let notice = match self.focus {
            BandFocus::Taken => notice.focus_first(),
            BandFocus::Left => notice,
        };
        let answers: Vec<_> = self
            .actions
            .iter()
            .enumerate()
            .map(|(index, label)| Choice::new(index, label))
            .collect();
        notice.show_actions(ui, self.label, &answers)
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::accesskit::Live;
    use eframe::egui::accesskit::Role;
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
        let text = harness.get_by_role_and_label(Role::Status, "Read me");
        assert_eq!(text.accesskit_node().live(), Live::Polite);
        assert!(harness.get_by_label("Close").is_focused());
        harness.get_by_label("Never again").click();
        harness.run();
        assert_eq!(*harness.state(), Some(1));
    }
}
