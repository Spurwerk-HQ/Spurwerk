// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The field that records the shortcut of a command (design system 11 §8).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs;
use flieder_egui::inputs::ShortcutEvent;
use spwk_ports_platform::api::Shortcut;
use spwk_ports_platform::api::ShortcutError;

use crate::field::FieldLabel;
use crate::field::LabelPlace;
use crate::focus;
use crate::kit::Kit;
use crate::shortcut_input;

/// What the user did with the shortcut of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutInput {
    /// These keys shall start the command.
    Pressed(Shortcut),
    /// The keys that were pressed are no shortcut.
    Refused(ShortcutError),
    /// No keys shall start the command.
    Removed,
}

/// Shows the shortcut of a command and records a new one once it is activated.
#[derive(Clone, Copy, Debug)]
#[must_use = "a field does nothing until it is shown"]
pub struct ShortcutField<'a> {
    key: IdSalt,
    label: FieldLabel<'a>,
    prompt: &'a str,
    keys: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> ShortcutField<'a> {
    /// A field for the command called `label`, which shows `prompt` while it waits for keys.
    ///
    /// The key is unique among the elements beside the field and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, prompt: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label: FieldLabel::above(label),
            prompt,
            keys: None,
            error: None,
        }
    }

    /// Shows `keys` as the shortcut of the command.
    pub const fn keys(mut self, keys: Option<&'a str>) -> Self {
        self.keys = keys;
        self
    }

    /// Sets where the label stands.
    pub const fn label_place(mut self, place: LabelPlace) -> Self {
        self.label.place = place;
        self
    }

    /// Says below the field what is wrong with the shortcut.
    pub const fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// Adds the field to `ui` over its whole width and returns what the user did with it.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Option<ShortcutInput> {
        let id = ui.make_persistent_id(self.key);
        kit.input(ui, |ui| {
            let field =
                inputs::ShortcutField::new(id, self.label.text, self.prompt).with_error(self.error);
            let field = match self.label.place {
                LabelPlace::Above => field,
                LabelPlace::Beside | LabelPlace::Leading => field.side_label(),
            };
            let event = field.show_response(ui, self.keys.unwrap_or_default(), |keys| {
                shortcut_input::binding(keys.logical_key, keys.modifiers, kit.platform())
            });
            focus::reveal_input(ui, &event.response);
            match event.inner? {
                ShortcutEvent::Recorded(keys) => Some(ShortcutInput::Pressed(keys)),
                ShortcutEvent::Cleared => Some(ShortcutInput::Removed),
                ShortcutEvent::Rejected(error) => Some(ShortcutInput::Refused(error)),
                _ => None,
            }
        })
    }
}

#[cfg(test)]
mod tests;
