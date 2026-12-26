// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a shortcut is written (design system 13 §2).

use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Key;
use spwk_ports_platform::api::Shortcut;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Platform;

const JOINT: &str = "+";
/// Keys that are called by what they write.
const SYMBOLS: [(Key, &str); 3] = [(Key::Comma, ","), (Key::Plus, "+"), (Key::Minus, "-")];

/// Writes `shortcut` in the notation of `platform`, with the names on the user's keyboard.
pub(crate) fn text(shortcut: Shortcut, platform: Platform, translator: &Translator) -> String {
    let held = shortcut.modifiers();
    let key = key_name(shortcut.key(), platform, translator);
    if platform == Platform::MacOs {
        let symbols = [(held.alt, '⌥'), (held.shift, '⇧'), (held.primary, '⌘')];
        let symbols = symbols.into_iter().filter(|(held, _)| *held);
        return symbols
            .map(|(_, symbol)| symbol)
            .chain(key.chars())
            .collect();
    }

    let control = (held.primary, control_name(translator));
    let shift = (held.shift, name(translator, MessageId::new("key-shift")));
    let alt = (held.alt, name(translator, MessageId::new("key-alt")));
    let modifiers = match platform {
        Platform::Linux => [shift, control, alt],
        Platform::Windows | Platform::MacOs => [control, alt, shift],
    };
    let modifiers = modifiers.into_iter().filter(|(held, _)| *held);
    let mut parts: Vec<String> = modifiers.map(|(_, name)| name).collect();
    parts.push(key);
    parts.join(JOINT)
}

/// Writes the keys of the emergency stop, one shortcut after the other.
pub(crate) fn stop_keys(platform: Platform, translator: &Translator) -> String {
    let escape = key_name(Key::Escape, platform, translator);
    let pause = key_name(Key::Pause, platform, translator);
    let shifted_escape = if platform == Platform::MacOs {
        ["⇧", &escape].concat()
    } else {
        [&name(translator, MessageId::new("key-shift")), &escape]
            .map(String::as_str)
            .join(JOINT)
    };
    [shifted_escape, pause].join(" ")
}

/// The name of the main modifier.
pub(crate) fn primary_name(platform: Platform, translator: &Translator) -> String {
    match platform {
        Platform::MacOs => "⌘".to_owned(),
        Platform::Windows | Platform::Linux => control_name(translator),
    }
}

fn control_name(translator: &Translator) -> String {
    name(translator, MessageId::new("key-control"))
}

fn key_name(key: Key, platform: Platform, translator: &Translator) -> String {
    if key == Key::Escape && platform == Platform::MacOs {
        "⎋".to_owned()
    } else if key == Key::Escape {
        name(translator, MessageId::new("key-escape"))
    } else if key == Key::Pause {
        name(translator, MessageId::new("key-pause"))
    } else {
        let symbol = SYMBOLS.iter().find(|(symbol_key, _)| *symbol_key == key);
        symbol.map_or(key.name(), |(_, symbol)| symbol).to_owned()
    }
}

fn name(translator: &Translator, id: MessageId) -> String {
    translator.text(id).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(keys: &str, platform: Platform, language: &str) -> String {
        let languages = spwk_l10n::api::Languages::bundled().unwrap();
        let translator = Translator::new(&languages, language).unwrap();
        text(keys.parse().unwrap(), platform, &translator)
    }

    #[test]
    fn follows_the_platform_and_the_language() {
        for (keys, platform, language, expected) in [
            (
                "Primary+Shift+S",
                Platform::Windows,
                "en-GB",
                "Ctrl+Shift+S",
            ),
            ("Primary+Shift+S", Platform::Linux, "en-GB", "Shift+Ctrl+S"),
            ("Primary+Shift+S", Platform::MacOs, "en-GB", "⇧⌘S"),
            (
                "Primary+Shift+S",
                Platform::Windows,
                "de-DE",
                "Strg+Umschalt+S",
            ),
            ("Primary+Comma", Platform::Linux, "de-DE", "Strg+,"),
            ("Primary+3", Platform::Windows, "en-GB", "Ctrl+3"),
            ("Alt+F4", Platform::Windows, "en-GB", "Alt+F4"),
        ] {
            assert_eq!(written(keys, platform, language), expected);
        }
    }
}
