// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the commands depend on.

use spwk_ui_canvas::api::Selection;

use crate::docking::full_screen::ScreenState;
use crate::project_desk::ProjectState;
use crate::workspace::Workspace;

/// The state of the workbench as menus and commands see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Situation<'a> {
    /// The current workspace.
    pub(crate) shown: Workspace,
    /// The state of the main window.
    pub(crate) screen: ScreenState,
    pub(crate) project: &'a ProjectState,
    pub(crate) selection: &'a Selection,
}
