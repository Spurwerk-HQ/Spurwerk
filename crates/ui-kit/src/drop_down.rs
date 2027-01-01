// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The drop-down list (design system 11 §5).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs::Bridge;
use flieder_egui::inputs::Choice;
use flieder_egui::inputs::Choices;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::platform::Platform;

/// One choice among many under a label.
#[derive(Clone, Copy, Debug)]
#[must_use = "a drop-down list does nothing until it is shown"]
pub struct DropDown<'a> {
    key: IdSalt,
    label: &'a str,
    options: &'a [&'a str],
    hint: Option<&'a str>,
}

impl<'a> DropDown<'a> {
    /// A list of `options` with a key that is unique among the elements beside it and the same in
    /// every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, options: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            options,
            hint: None,
        }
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
        let choice = Choices::new(id, self.label, &choices)
            .bridge(bridge)
            .with_hint(self.hint)
            .combo_response(ui, Some(selected), "");
        focus::reveal_input(ui, &choice.response);
        if choice.opened || choice.confirmed.is_some() {
            keys::take_activation(ui);
        }
        choice.confirmed.filter(|choice| *choice != selected)
    }
}

#[cfg(test)]
mod tests;
