// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menu bar that the platform draws instead of the window (ADR-0056).

use std::fmt::Debug;

use crate::menu::CommandId;
use crate::menu::Menu;

/// Learns which command the user chose in the menus.
pub type MenuReport = Box<dyn Fn(CommandId) + Send + Sync>;

/// The menu bar of the platform.
///
/// Belongs to the main thread.
pub trait NativeMenuBar: Debug {
    /// Lets `report` learn each of `commands` that the user chooses, by pointer or by shortcut.
    fn install(&mut self, commands: Vec<CommandId>, report: MenuReport);

    /// Shows `menus` instead of those shown before; the first one is the menu of the program.
    ///
    /// # Errors
    ///
    /// Returns [`MenuBarError`] when the platform refuses a menu.
    fn show(&mut self, menus: &[Menu]) -> Result<(), MenuBarError>;
}

/// Why the platform shows no menus.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the platform refuses the menus: {0}")]
pub struct MenuBarError(String);

impl MenuBarError {
    /// Keeps the reason that the platform gives.
    #[must_use]
    pub fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }
}
