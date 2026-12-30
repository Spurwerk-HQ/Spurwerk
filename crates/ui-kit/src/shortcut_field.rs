// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The field that records the shortcut of a command (design system 11 §8).

use eframe::egui::AsIdSalt;
use eframe::egui::Event;
use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use flieder_egui::inputs;
use flieder_egui::inputs::ShortcutEvent;
use spwk_ports_platform::api::Shortcut;
use spwk_ports_platform::api::ShortcutError;

use crate::field;
use crate::field::FieldLabel;
use crate::field::LabelPlace;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::shortcut_input;
use crate::state;
use crate::text;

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

/// The field waits for keys.
#[derive(Clone, Copy)]
struct Recording;

/// What keys do to a field that waits for them.
enum Recorded {
    Input(ShortcutInput),
    Cancelled,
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
        if self.label.place == LabelPlace::Above && kit.uses_standard_inputs() {
            let field =
                inputs::ShortcutField::new(id, self.label.text, self.prompt).with_error(self.error);
            let event = field.show_response(ui, self.keys.unwrap_or_default(), |keys| {
                shortcut_input::binding(keys.logical_key, keys.modifiers, kit.platform())
            });
            focus::reveal_input(ui, &event.response);
            return match event.inner? {
                ShortcutEvent::Recorded(keys) => Some(ShortcutInput::Pressed(keys)),
                ShortcutEvent::Cleared => Some(ShortcutInput::Removed),
                ShortcutEvent::Rejected(error) => Some(ShortcutInput::Refused(error)),
                _ => None,
            };
        }
        self.label.show(ui, kit, id, |ui, label_id| {
            let (input, recording) = follow(ui, kit, id);
            let layout = ControlLayout::new(ui, ControlRole::Action);
            let value = if recording.is_some() {
                self.prompt
            } else {
                self.keys.unwrap_or_default()
            };
            let width = ui.available_width() - 2.0 * kit.inset();
            let line = text::wrapped(ui, value, layout.font, width);
            let height = layout.minimum.y.max(line.size().y);
            let field = field::field_box(ui, kit, id, self.error, height);
            let recording = if field.response.clicked() {
                keys::take_activation(ui);
                field.response.request_focus();
                ui.ctx().request_repaint();
                Some(Recording)
            } else {
                recording
            };
            text::paint_line(ui, field.place, line, field.colour);
            let enabled = field.response.enabled();
            let info = || WidgetInfo::labeled(Role::Button, enabled, "");
            field.response.widget_info(info);
            ui.accesskit_node_builder(id, |node| {
                node.set_value(value);
                node.push_labelled_by(label_id.accesskit_id());
            });
            field::explain(ui, kit, id, self.error, None);

            if let Some(recording) = recording {
                state::keep(ui, id, recording);
            }
            input
        })
    }
}

/// Follows the keys of this pass before egui sees them as a click on the field.
fn follow(ui: &Ui, kit: &Kit, id: Id) -> (Option<ShortcutInput>, Option<Recording>) {
    let recording: Option<Recording> = state::take(ui, id);
    if focus::focused(ui) != Some(id) {
        return (None, None);
    }
    if recording.is_none() {
        let removed = keys::take(ui, Key::Delete) || keys::take(ui, Key::Backspace);
        return (removed.then_some(ShortcutInput::Removed), None);
    }

    let keys = EventFilter {
        tab: false,
        ..focus::ALL_KEYS
    };
    focus::hold(ui, id, keys);
    if keys::take_cancel(ui, kit) {
        return (None, None);
    }
    match shortcut_input::take_first(ui, |event| recorded(event, kit)) {
        Some(Recorded::Input(input)) => (Some(input), None),
        Some(Recorded::Cancelled) => (None, None),
        None => (None, recording),
    }
}

fn recorded(event: &Event, kit: &Kit) -> Option<Recorded> {
    if let Event::Key {
        key,
        pressed: true,
        modifiers,
        ..
    } = event
        && modifiers.is_none()
    {
        if matches!(key, Key::Delete | Key::Backspace) {
            return Some(Recorded::Input(ShortcutInput::Removed));
        }
        if *key == Key::Tab {
            return Some(Recorded::Cancelled);
        }
    }
    let input = match shortcut_input::pressed(event, kit.platform())? {
        Ok(shortcut) => ShortcutInput::Pressed(shortcut),
        Err(error) => ShortcutInput::Refused(error),
    };
    Some(Recorded::Input(input))
}

#[cfg(test)]
mod tests;
