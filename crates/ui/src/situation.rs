// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the commands depend on.

use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Journey;
use spwk_ui_canvas::api::GridSnap;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::Tool;

use crate::clipboard::Clipboard;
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
    /// The way between the two selected pieces.
    pub(crate) way: Option<&'a Journey>,
    /// The tool of the plan in use.
    pub(crate) tool: Tool,
    pub(crate) hand: HandState,
    pub(crate) clipboard: &'a Clipboard,
    /// Whether the dots of the grid draw pieces to them.
    pub(crate) grid_snap: GridSnap,
    /// The layer that takes new track, if one does.
    pub(crate) layer: Option<ObjectId>,
    pub(crate) export: ExportState,
}

/// Whether the user is about to place a piece of track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HandState {
    Empty,
    Holding,
}

/// Whether this build writes files for other programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExportState {
    /// It holds at least one exporter.
    Possible,
    /// It holds no exporter.
    Missing,
}
