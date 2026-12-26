// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Keys that no command can take because something else needs them (design system 13 §4).

use spwk_ports_platform::api::Key;
use spwk_ports_platform::api::Shortcut;
use spwk_ui_kit::api::Platform;

/// Whether the platform, text fields or the window's own navigation need `shortcut`.
pub(crate) fn is_reserved(shortcut: Shortcut, platform: Platform) -> bool {
    is_navigation(shortcut)
        || is_text_editing(shortcut)
        || match platform {
            Platform::Windows => is_reserved_beside_macos(shortcut),
            Platform::Linux => is_reserved_beside_macos(shortcut) || is_reserved_by_kde(shortcut),
            Platform::MacOs => is_reserved_by_macos(shortcut),
        }
}

/// The menu bar and the cycle through the panels.
fn is_navigation(shortcut: Shortcut) -> bool {
    matches!(shortcut.key(), Key::F6 | Key::F10) && !shortcut.modifiers().primary
}

/// Undo, redo, the clipboard and selecting everything.
pub(crate) fn is_text_editing(shortcut: Shortcut) -> bool {
    let held = shortcut.modifiers();
    let editing = [Key::A, Key::C, Key::V, Key::X, Key::Y, Key::Z];
    held.primary && !held.alt && editing.contains(&shortcut.key())
}

/// Window commands, access keys, the keys of `AltGr` and the start menu.
fn is_reserved_beside_macos(shortcut: Shortcut) -> bool {
    let key = shortcut.key();
    if shortcut.modifiers().alt {
        let is_free = (Key::F1..=Key::F12).contains(&key) && !(Key::F4..=Key::F8).contains(&key);
        return shortcut.modifiers().primary || !is_free;
    }
    key == Key::Escape
}

/// The overview of windows and showing the desktop.
fn is_reserved_by_kde(shortcut: Shortcut) -> bool {
    shortcut.modifiers().primary && matches!(shortcut.key(), Key::F9 | Key::F12)
}

/// Forcing a program to quit and zooming the screen.
fn is_reserved_by_macos(shortcut: Shortcut) -> bool {
    let held = shortcut.modifiers();
    let system = [Key::Escape, Key::Plus, Key::Minus, Key::Digit8];
    held.primary && held.alt && system.contains(&shortcut.key())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reserved(keys: &str) -> [bool; 3] {
        let shortcut = keys.parse().unwrap();
        [Platform::Windows, Platform::MacOs, Platform::Linux]
            .map(|platform| is_reserved(shortcut, platform))
    }

    #[test]
    fn each_platform_keeps_its_own_keys() {
        for (keys, expected) in [
            ("Primary+K", [false, false, false]),
            ("F5", [false, false, false]),
            ("F10", [true, true, true]),
            ("Shift+F6", [true, true, true]),
            ("Primary+C", [true, true, true]),
            ("Primary+Shift+Z", [true, true, true]),
            ("Alt+D", [true, false, true]),
            ("Alt+F7", [true, false, true]),
            ("Alt+F2", [false, false, false]),
            ("Primary+Alt+K", [true, false, true]),
            ("Primary+Escape", [true, false, true]),
            ("Primary+F12", [false, false, true]),
            ("Primary+Alt+Escape", [true, true, true]),
        ] {
            assert_eq!(reserved(keys), expected, "{keys}");
        }
    }
}
