// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the main window is given at the start.

use std::sync::Arc;

use spwk_l10n::api::Languages;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::NativeMenuBar;
use spwk_theme::api::InstalledTheme;

use crate::help::Guide;
use crate::look::PlatformLooks;
use crate::message_desk::MessageDesk;
use crate::operation_desk::OperationDesk;
use crate::path_dialog::Places;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::project_desk::ProjectDesk;
use crate::record_store::RecordStore;
use crate::stop_desk::LastStop;
use crate::stop_desk::StopDesk;
use crate::stop_desk::StopTrigger;
use crate::supervision::Supervision;
use crate::workspace::Workspace;

/// What the main window is given at the start.
#[derive(Debug)]
pub struct Setup {
    /// The languages that can be chosen; English is among them.
    pub languages: Languages,
    /// The default theme and the others that can be chosen.
    pub themes: (InstalledTheme, Vec<InstalledTheme>),
    /// Reports appearance changes without blocking the window.
    pub looks: Box<dyn PlatformLooks>,
    /// The first workspace and the others of this build.
    pub workspaces: (Workspace, Vec<Workspace>),
    /// What the user chose.
    pub preferences: Preferences,
    /// What the program runs without, in sentences for the user.
    pub notices: Vec<String>,
    /// Keeps what the user changes.
    pub store: Box<dyn PreferenceStore>,
    /// Holds the open Project.
    pub desk: Box<dyn ProjectDesk>,
    /// Runs the layout.
    pub operation: Box<dyn OperationDesk>,
    /// Keeps the messages of the backends for the protocol monitor.
    pub messages: Box<dyn MessageDesk>,
    /// Writes what the protocol monitor recorded.
    pub records: Box<dyn RecordStore>,
    /// Tells and releases the emergency stop.
    pub stop: Box<dyn StopDesk>,
    /// Triggers the emergency stop.
    pub stop_trigger: Arc<dyn StopTrigger>,
    /// Stops the layout when the windows go for good.
    pub last_stop: Box<dyn LastStop>,
    /// Watches over the windows while something can run on the layout.
    pub supervision: Box<dyn Supervision>,
    /// Asks the user for files.
    pub chooser: Box<dyn FileChooser>,
    /// Tells what is on the disk, for the dialog that takes the place of the platform's.
    pub places: Box<dyn Places>,
    /// The menu bar of the platform, where it takes the place of the one in the window.
    pub menu_bar: Option<Box<dyn NativeMenuBar>>,
    /// Opens the user guide.
    pub guide: Box<dyn Guide>,
    /// Whether the program can be an X11 client; asked only on Linux, where the user wants it.
    pub has_x11: fn() -> bool,
}
