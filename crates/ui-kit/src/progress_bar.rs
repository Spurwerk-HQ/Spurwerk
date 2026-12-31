// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How far work has come (design system 12 §9).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::progress;

use crate::kit::Kit;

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
    pub fn show(self, ui: &mut Ui, _kit: &Kit, percent: u8) {
        let percent = percent.min(WHOLE);
        ui.push_id(self.key, |ui| {
            let fraction = f32::from(percent) / f32::from(WHOLE);
            progress::show_task(ui, fraction, self.label, self.text)
        });
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::accesskit::Role;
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
