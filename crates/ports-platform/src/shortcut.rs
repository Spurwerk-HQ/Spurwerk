// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Keys that start a command.

use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// A key with the modifiers held while it is pressed.
///
/// No shortcut takes a key of the emergency stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Shortcut {
    modifiers: Modifiers,
    key: Key,
}

/// The modifiers of a shortcut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Modifiers {
    /// Command on macOS, Ctrl elsewhere.
    pub primary: bool,
    /// Shift.
    pub shift: bool,
    /// Option on macOS, Alt elsewhere.
    pub alt: bool,
}

/// Why keys are no shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ShortcutError {
    /// The keys belong to the emergency stop.
    #[error("the keys belong to the emergency stop")]
    EmergencyStop,
    /// The key writes text or moves the focus unless a modifier is held.
    #[error("the key needs a modifier")]
    NeedsModifier,
    /// The text names no key.
    #[error("unknown key")]
    UnknownKey,
}

impl Shortcut {
    /// Makes a shortcut of `key` with `modifiers` held.
    ///
    /// # Errors
    ///
    /// Returns [`ShortcutError`] when the keys belong to the emergency stop or already do something
    /// in every text field.
    pub fn new(modifiers: Modifiers, key: Key) -> Result<Self, ShortcutError> {
        if key == Key::Pause || (key == Key::Escape && modifiers.shift) {
            return Err(ShortcutError::EmergencyStop);
        }

        let modified = modifiers.primary || modifiers.alt;
        if modified || key.is_function_key() {
            Ok(Self { modifiers, key })
        } else {
            Err(ShortcutError::NeedsModifier)
        }
    }

    /// The modifiers that are held.
    #[must_use]
    pub const fn modifiers(self) -> Modifiers {
        self.modifiers
    }

    /// The key that is pressed.
    #[must_use]
    pub const fn key(self) -> Key {
        self.key
    }
}

const PRIMARY: &str = "Primary";
const SHIFT: &str = "Shift";
const ALT: &str = "Alt";
const JOINT: char = '+';

/// The form in which settings store a shortcut, such as `Primary+Shift+S`.
impl Display for Shortcut {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Modifiers {
            primary,
            shift,
            alt,
        } = self.modifiers;
        for (held, name) in [(primary, PRIMARY), (shift, SHIFT), (alt, ALT)] {
            if held {
                write!(formatter, "{name}{JOINT}")?;
            }
        }
        formatter.write_str(self.key.name())
    }
}

impl FromStr for Shortcut {
    type Err = ShortcutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parts = text.split(JOINT);
        let key = parts.next_back().and_then(Key::from_name);
        let mut modifiers = Modifiers::default();
        for part in parts {
            match part {
                PRIMARY => modifiers.primary = true,
                SHIFT => modifiers.shift = true,
                ALT => modifiers.alt = true,
                _ => return Err(ShortcutError::UnknownKey),
            }
        }
        Self::new(modifiers, key.ok_or(ShortcutError::UnknownKey)?)
    }
}

/// Declares the keys with the names that settings store.
macro_rules! keys {
    ($($key:ident = $name:literal,)+) => {
        /// A key of the keyboard, by what it writes or does and not by its place.
        #[expect(missing_docs, reason = "each variant is named after its key")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum Key {
            $($key,)+
        }

        impl Key {
            /// Every key.
            pub const ALL: &'static [Self] = &[$(Self::$key,)+];

            /// The name as settings store it.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$key => $name,)+
                }
            }
        }
    };
}

keys! {
    A = "A", B = "B", C = "C", D = "D", E = "E", F = "F", G = "G", H = "H", I = "I", J = "J",
    K = "K", L = "L", M = "M", N = "N", O = "O", P = "P", Q = "Q", R = "R", S = "S", T = "T",
    U = "U", V = "V", W = "W", X = "X", Y = "Y", Z = "Z",
    Digit0 = "0", Digit1 = "1", Digit2 = "2", Digit3 = "3", Digit4 = "4",
    Digit5 = "5", Digit6 = "6", Digit7 = "7", Digit8 = "8", Digit9 = "9",
    F1 = "F1", F2 = "F2", F3 = "F3", F4 = "F4", F5 = "F5", F6 = "F6",
    F7 = "F7", F8 = "F8", F9 = "F9", F10 = "F10", F11 = "F11", F12 = "F12",
    Comma = "Comma", Plus = "Plus", Minus = "Minus",
    Escape = "Escape", Pause = "Pause",
}

impl Key {
    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|key| key.name() == name)
    }

    fn is_function_key(self) -> bool {
        (Self::F1..=Self::F12).contains(&self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Modifiers = Modifiers {
        primary: false,
        shift: false,
        alt: false,
    };

    #[test]
    fn a_shortcut_survives_its_stored_form() {
        for text in ["Primary+Shift+S", "Primary+Shift+Alt+Comma", "F11", "Alt+4"] {
            let shortcut: Shortcut = text.parse().unwrap();
            assert_eq!(shortcut.to_string(), text);
        }
    }

    #[test]
    fn no_shortcut_takes_a_key_of_the_emergency_stop() {
        for primary in [false, true] {
            for alt in [false, true] {
                for (shift, key) in [(true, Key::Escape), (false, Key::Pause), (true, Key::Pause)] {
                    let modifiers = Modifiers {
                        primary,
                        shift,
                        alt,
                    };
                    assert_eq!(
                        Shortcut::new(modifiers, key),
                        Err(ShortcutError::EmergencyStop),
                        "{modifiers:?} {key:?}"
                    );
                }
            }
        }
        assert_eq!(
            "Shift+Escape".parse::<Shortcut>(),
            Err(ShortcutError::EmergencyStop)
        );
    }

    #[test]
    fn a_key_that_writes_text_needs_a_modifier() {
        let shift = Modifiers {
            shift: true,
            ..PLAIN
        };
        for modifiers in [PLAIN, shift] {
            assert_eq!(
                Shortcut::new(modifiers, Key::S),
                Err(ShortcutError::NeedsModifier)
            );
        }
        assert!(Shortcut::new(PLAIN, Key::F1).is_ok());
    }

    #[test]
    fn unknown_names_are_refused() {
        for text in ["", "+", "Primary+", "Super+S", "Primary+s"] {
            assert_eq!(
                text.parse::<Shortcut>(),
                Err(ShortcutError::UnknownKey),
                "{text}"
            );
        }
    }
}
