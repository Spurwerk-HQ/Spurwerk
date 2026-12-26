// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menus of the program, from which a window or the platform draws its menu bar (ADR-0056).

use crate::shortcut::Shortcut;

/// The stable ID of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId(&'static str);

impl CommandId {
    /// Names a command; the ID stays the same in every version.
    #[must_use]
    pub const fn new(id: &'static str) -> Self {
        Self(id)
    }

    /// The ID as settings store it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// One menu of the menu bar, with its texts in the user's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    /// The word in the menu bar.
    pub title: String,
    /// What the menu lists, from top to bottom.
    pub entries: Vec<MenuEntry>,
}

/// One line of a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MenuEntry {
    /// Starts a command.
    Item(MenuItem),
    /// A line between two groups of items.
    Separator,
    /// Lets the platform do something of its own; a window leaves it out.
    Platform(PlatformItem),
}

/// The line of a menu that the platform carries out itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatformItem {
    /// What the platform does.
    pub action: PlatformAction,
    /// What the user reads.
    pub label: String,
}

/// What a platform does with the windows of its programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlatformAction {
    /// Hides the windows of this program.
    Hide,
    /// Hides the windows of all other programs.
    HideOthers,
    /// Shows the windows of all programs again.
    ShowAll,
}

/// The line of a menu that starts a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    /// The command it starts.
    pub command: CommandId,
    /// What the user reads.
    pub label: String,
    /// The keys that start the command without the menu.
    pub shortcut: Option<ItemShortcut>,
    /// What the item shows about a state.
    pub mark: ItemMark,
    /// Whether the command can start now; the item is shown either way.
    pub availability: Availability,
    /// Why the command cannot start now, in the user's language.
    pub obstacle: Option<String>,
}

/// A shortcut beside a menu item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemShortcut {
    /// The keys.
    pub keys: Shortcut,
    /// The keys in the notation of the platform and the user's language.
    pub text: String,
}

/// What a menu item shows about a state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemMark {
    /// The item has no state.
    None,
    /// An option that is on or off.
    Check(Marked),
    /// One choice of a group.
    Radio(Marked),
}

impl Marked {
    /// Whether `is_marked` holds.
    #[must_use]
    pub const fn when(is_marked: bool) -> Self {
        if is_marked { Self::Yes } else { Self::No }
    }
}

/// Whether an option is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Marked {
    /// The option is on or the choice is taken.
    Yes,
    /// The option is off or another choice is taken.
    No,
}

/// Whether a command can start now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Availability {
    /// The command can start.
    Available,
    /// The command cannot start in the current state of the program.
    Unavailable,
}
