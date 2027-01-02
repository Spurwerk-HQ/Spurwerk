// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the main window is given at the start.

use spwk_document::api::Date;
use spwk_l10n::api::Languages;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_ports_interchange::api::VehicleImporterDescriptor;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::NativeMenuBar;
use spwk_theme::api::InstalledTheme;

use crate::backup_desk::BackupDesk;
use crate::browser::Browser;
use crate::exporters::Exporters;
use crate::look::PlatformLooks;
use crate::pack_desk::PackDesk;
use crate::path_dialog::Places;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::project_desk::ProjectDesk;
use crate::removal_desk::RemovalDesk;
use crate::workspace::Workspace;

/// What the main window is given at the start.
#[derive(Debug)]
pub struct Setup {
    /// The languages that can be chosen; English is among them.
    pub languages: Languages,
    /// The default theme and the others that can be chosen.
    pub themes: (InstalledTheme, Vec<InstalledTheme>),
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
    /// Keeps the themes and languages of the user.
    pub packs: Box<dyn PackDesk>,
    /// Backs up and restores the data of the user.
    pub backups: Box<dyn BackupDesk>,
    /// Finds and deletes the data of other pre-releases.
    pub removal: Box<dyn RemovalDesk>,
    /// Asks the user for files.
    pub chooser: Box<dyn FileChooser>,
    /// Tells what is on the disk, for the dialog that takes the place of the platform's.
    pub places: Box<dyn Places>,
    /// The exporters of this build.
    pub exporters: Exporters,
    /// The importers of articles of this build, in the order in which the user sees them.
    pub importers: Vec<CatalogueImporterDescriptor>,
    /// The importers of layouts of this build.
    pub layout_importers: Vec<LayoutImporterDescriptor>,
    /// The importers of lists of this build, in the order in which the user sees them.
    pub list_importers: Vec<ListImporterDescriptor>,
    /// The importers of vehicles of this build.
    pub vehicle_importers: Vec<VehicleImporterDescriptor>,
    /// The day that documents name.
    pub today: fn() -> Option<Date>,
    /// Opens the user guide and pages of the web.
    pub browser: Box<dyn Browser>,
    /// Tells how the platform wants programs to look.
    pub looks: Box<dyn PlatformLooks>,
    /// The menu bar of the platform, where it takes the place of the one in the window.
    pub menu_bar: Option<Box<dyn NativeMenuBar>>,
    /// Whether the program can be an X11 client; asked only on Linux, where the user wants it.
    pub has_x11: fn() -> bool,
}
