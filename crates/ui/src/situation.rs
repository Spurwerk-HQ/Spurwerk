// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the commands depend on.

use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Journey;
use spwk_ui_canvas::api::GridView;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::Tool;

use crate::clipboard::Clipboard;
use crate::docking::full_screen::ScreenState;
use crate::overlay::Overlay;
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
    /// The way between the two selected pieces.
    pub(crate) way: Option<&'a Journey>,
    /// The tool of the plan in use.
    pub(crate) tool: Tool,
    pub(crate) hand: HandState,
    pub(crate) clipboard: &'a Clipboard,
    pub(crate) grid: GridView,
    pub(crate) overlay: Option<Overlay>,
    /// The layer that takes new track, if one does.
    pub(crate) layer: Option<ObjectId>,
    pub(crate) abilities: Abilities,
}

impl Situation<'_> {
    /// Whether undo and redo are about the Collection and not about the Project.
    pub(crate) fn edits_collection(&self) -> bool {
        self.shown == Workspace::Manage
    }
}

/// What the commands depend on besides the Project and its views.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Surroundings<'a> {
    /// The current workspace.
    pub(crate) shown: Workspace,
    /// The state of the main window.
    pub(crate) screen: ScreenState,
    pub(crate) clipboard: &'a Clipboard,
    pub(crate) abilities: Abilities,
}

/// Whether the user is about to place a piece of track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HandState {
    Empty,
    Holding,
}

/// What this build can do with files of other programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Abilities {
    /// Writing them.
    pub(crate) export: Ability,
    /// Opening the layouts in them.
    pub(crate) layout_import: Ability,
    /// Reading lists of articles.
    pub(crate) list_import: Ability,
    /// Reading the vehicles in them.
    pub(crate) vehicle_import: Ability,
}

/// Whether this build holds a component for something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ability {
    Given,
    Missing,
}

impl Ability {
    pub(crate) const fn given(is_given: bool) -> Self {
        if is_given { Self::Given } else { Self::Missing }
    }
}
