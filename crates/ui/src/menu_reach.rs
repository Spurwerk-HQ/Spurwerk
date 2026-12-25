// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the menus can start while something else needs the keys.

use spwk_ports_platform::api::Shortcut;

use crate::command::Command;
use crate::reserved_keys;

/// What the menus of the platform can start; they get every key before the windows do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuReach {
    /// Every command and its shortcut.
    Everything,
    /// Every command; the keys for editing text belong to the text that the user types.
    BesideText,
    /// The commands that work over a dialog; the dialog gets every key.
    BehindDialog,
}

impl MenuReach {
    pub(crate) fn allows(self, command: Command) -> bool {
        self != Self::BehindDialog || matches!(command, Command::Guide | Command::Quit)
    }

    /// Whether the menus may take `keys`.
    pub(crate) fn leaves(self, keys: Shortcut) -> bool {
        match self {
            Self::Everything => true,
            Self::BesideText => !reserved_keys::is_text_editing(keys),
            Self::BehindDialog => false,
        }
    }
}
