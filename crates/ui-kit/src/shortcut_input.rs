// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The key presses that start commands.

use eframe::egui::Event;
use eframe::egui::Key as PressedKey;
use eframe::egui::Modifiers as HeldModifiers;
use eframe::egui::Ui;
use spwk_ports_platform::api::Key;
use spwk_ports_platform::api::Modifiers;
use spwk_ports_platform::api::Shortcut;
use spwk_ports_platform::api::ShortcutError;

use crate::kit::Kit;
use crate::platform::Platform;

/// Takes the first key press of this pass that `wanted` finds a value for.
///
/// Nothing behind sees the keys that were taken.
pub fn take_shortcut<T>(
    ui: &Ui,
    kit: &Kit,
    mut wanted: impl FnMut(Shortcut) -> Option<T>,
) -> Option<T> {
    take_first(ui, |event| {
        let shortcut = pressed(event, kit.platform())?.ok()?;
        wanted(shortcut)
    })
}

/// Takes the first event of this pass that `wanted` finds a value for.
pub(crate) fn take_first<T>(ui: &Ui, wanted: impl FnMut(&Event) -> Option<T>) -> Option<T> {
    ui.input_mut(|input| {
        let mut wanted = wanted;
        let (index, value) = input
            .events
            .iter()
            .enumerate()
            .find_map(|(index, event)| Some((index, wanted(event)?)))?;
        input.events.remove(index);
        Some(value)
    })
}

/// The shortcut that `event` presses, or `None` when it presses no key or a modifier alone.
pub(crate) fn pressed(
    event: &Event,
    platform: Platform,
) -> Option<Result<Shortcut, ShortcutError>> {
    let (key, held) = if let Event::Key {
        key,
        pressed: true,
        repeat: false,
        modifiers,
        ..
    } = event
    {
        (*key, *modifiers)
    } else {
        (clipboard_key(event)?, HeldModifiers::COMMAND)
    };
    if is_modifier(key) {
        return None;
    }
    Some(binding(key, held, platform))
}

pub(crate) fn binding(
    key: PressedKey,
    held: HeldModifiers,
    platform: Platform,
) -> Result<Shortcut, ShortcutError> {
    let is_control = platform == Platform::MacOs && held.ctrl;
    let Some(key) = known(key).filter(|_| !is_control) else {
        return Err(ShortcutError::UnknownKey);
    };
    let modifiers = Modifiers {
        primary: held.command,
        // Many keyboards write the plus sign only with Shift.
        shift: held.shift && key != Key::Plus,
        alt: held.alt,
    };
    Shortcut::new(modifiers, key)
}

/// The key that egui replaced with a clipboard event.
fn clipboard_key(event: &Event) -> Option<PressedKey> {
    if matches!(event, Event::Copy) {
        Some(PressedKey::C)
    } else if matches!(event, Event::Cut) {
        Some(PressedKey::X)
    } else if matches!(event, Event::Paste(_)) {
        Some(PressedKey::V)
    } else {
        None
    }
}

/// The key under the name that both sides give it.
fn known(pressed: PressedKey) -> Option<Key> {
    // The keys that zoom in are Ctrl and the plus sign, on many keyboards without its Shift.
    let is_plus = pressed == PressedKey::Equals;
    let name = if is_plus {
        Key::Plus.name()
    } else {
        pressed.name()
    };
    Key::ALL.iter().copied().find(|key| key.name() == name)
}

fn is_modifier(key: PressedKey) -> bool {
    matches!(
        key,
        PressedKey::ShiftLeft
            | PressedKey::ShiftRight
            | PressedKey::ControlLeft
            | PressedKey::ControlRight
            | PressedKey::AltLeft
            | PressedKey::AltRight
            | PressedKey::SuperLeft
            | PressedKey::SuperRight
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_of_a_shortcut_can_be_pressed() {
        for key in Key::ALL {
            let pressed = PressedKey::from_name(key.name());
            assert_eq!(pressed.and_then(known), Some(*key), "{key:?}");
        }
    }

    #[test]
    fn the_plus_sign_needs_no_exact_key() {
        let shift = HeldModifiers::COMMAND | HeldModifiers::SHIFT;
        let plus = [
            (PressedKey::Plus, HeldModifiers::COMMAND),
            (PressedKey::Plus, shift),
            (PressedKey::Equals, HeldModifiers::COMMAND),
        ];
        for (key, modifiers) in plus {
            let event = Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            let expected = Some("Primary+Plus".parse());
            assert_eq!(pressed(&event, Platform::Windows), expected, "{key:?}");
        }
    }

    #[test]
    fn control_is_no_modifier_of_a_shortcut_on_macos() {
        let event = |modifiers| Event::Key {
            key: PressedKey::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let control = event(HeldModifiers::CTRL | HeldModifiers::ALT);
        let unknown = Some(Err(ShortcutError::UnknownKey));
        assert_eq!(pressed(&control, Platform::MacOs), unknown);
        let command = event(HeldModifiers::COMMAND);
        let expected = Some("Primary+S".parse());
        assert_eq!(pressed(&command, Platform::MacOs), expected);
    }
}
