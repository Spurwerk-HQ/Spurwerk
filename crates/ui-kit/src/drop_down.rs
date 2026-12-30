// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The drop-down list (design system 11 §5).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs::Bridge;
use flieder_egui::inputs::Choice;
use flieder_egui::inputs::Choices;

use crate::field::FieldLabel;
use crate::field::LabelPlace;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::platform::Platform;

/// One choice among many under a label.
#[derive(Clone, Copy, Debug)]
#[must_use = "a drop-down list does nothing until it is shown"]
pub struct DropDown<'a> {
    key: IdSalt,
    label: FieldLabel<'a>,
    options: &'a [&'a str],
    hint: Option<&'a str>,
    no_choice: &'a str,
}

impl<'a> DropDown<'a> {
    /// A list of `options` with a key that is unique among the elements beside it and the same in
    /// every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, options: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label: FieldLabel::above(label),
            options,
            hint: None,
            no_choice: "",
        }
    }

    /// Sets where the label stands.
    pub const fn label_place(mut self, place: LabelPlace) -> Self {
        self.label.place = place;
        self
    }

    /// Sets what the field shows for a selection that is none of the options, such as "Mixed".
    pub const fn no_choice(mut self, no_choice: &'a str) -> Self {
        self.no_choice = no_choice;
        self
    }

    /// Sets a text below the field that describes it.
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Adds the field to `ui` over its whole width, showing the option at `selected`.
    ///
    /// Returns the index of another option once the user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, selected: usize) -> Option<usize> {
        let id = ui.make_persistent_id(self.key);
        kit.input(ui, |ui| {
            let choices: Vec<_> = self
                .options
                .iter()
                .enumerate()
                .map(|(index, label)| Choice::new(index, label))
                .collect();
            let bridge = match kit.platform() {
                Platform::Linux => Bridge::AtSpi,
                Platform::Windows | Platform::MacOs => Bridge::Native,
            };
            let list = Choices::new(id, self.label.text, &choices)
                .bridge(bridge)
                .with_hint(self.hint);
            let list = match self.label.place {
                LabelPlace::Above => list,
                LabelPlace::Beside | LabelPlace::Leading => list.side_label(),
            };
            let current = (selected < self.options.len()).then_some(selected);
            let choice = list.combo_response(ui, current, self.no_choice);
            focus::reveal_input(ui, &choice.response);
            if choice.opened || choice.confirmed.is_some() {
                keys::take_activation(ui);
            }
            choice.confirmed.filter(|choice| *choice != selected)
        })
    }
}

#[cfg(test)]
mod tests;
