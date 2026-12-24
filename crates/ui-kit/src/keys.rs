// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Key presses that a component takes for itself.

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Ui;

use crate::kit::Kit;
use crate::platform::Platform;

/// Takes a press of `key` without modifiers, so that nothing behind the component sees it.
pub(crate) fn take(ui: &Ui, key: Key) -> bool {
    take_with(ui, Modifiers::NONE, key)
}

/// Whether `key` is pressed without modifiers.
pub(crate) fn is_pressed(ui: &Ui, wanted: Key) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                Event::Key { key, pressed: true, modifiers, .. }
                    if *key == wanted && modifiers.is_none()
            )
        })
    })
}

/// Takes a press of `key` with exactly these modifiers.
#[must_use]
pub fn take_with(ui: &Ui, wanted: Modifiers, wanted_key: Key) -> bool {
    ui.input_mut(|input| {
        let before = input.events.len();
        input.events.retain(|event| {
            !matches!(
                event,
                Event::Key { key, pressed: true, modifiers, .. }
                    if *key == wanted_key && modifiers.matches_exact(wanted)
            )
        });
        input.events.len() != before
    })
}

/// Takes what cancels the innermost state: Escape, on macOS also Command and the full stop.
///
/// Shift+Escape is the emergency stop and never cancels anything.
pub(crate) fn take_cancel(ui: &Ui, kit: &Kit) -> bool {
    let escape = take(ui, Key::Escape);
    let command_stop =
        kit.platform() == Platform::MacOs && take_with(ui, Modifiers::COMMAND, Key::Period);
    escape || command_stop
}

/// Takes Enter and Space, which activate the focused element.
pub(crate) fn take_activation(ui: &Ui) -> bool {
    let enter = take(ui, Key::Enter);
    let space = take(ui, Key::Space);
    enter || space
}
